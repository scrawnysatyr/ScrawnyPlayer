use rodio::{source::SeekError, Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;
use symphonia::core::{
    audio::{AudioBufferRef, SampleBuffer, SignalSpec},
    codecs::{Decoder as SymphoniaCodecDecoder, DecoderOptions, CODEC_TYPE_NULL},
    errors::Error as SymphoniaError,
    formats::{FormatOptions, FormatReader, SeekMode, SeekTo, SeekedTo},
    io::{MediaSource, MediaSourceStream},
    meta::MetadataOptions,
    probe::Hint,
    units::Time,
};

const MAX_DECODE_RETRIES: usize = 3;

struct SymphoniaSource {
    decoder: Box<dyn SymphoniaCodecDecoder>,
    format: Box<dyn FormatReader>,
    track_id: u32,
    current_frame_offset: usize,
    total_duration: Option<Time>,
    buffer: SampleBuffer<i16>,
    spec: SignalSpec,
}

impl SymphoniaSource {
    fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("Failed to open audio file: {e}"))?;
        let mss = MediaSourceStream::new(Box::new(file) as Box<dyn MediaSource>, Default::default());

        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }

        let format_opts = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };
        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &format_opts, &MetadataOptions::default())
            .map_err(|e| format!("Probe error: {e}"))?;

        let mut format = probed.format;
        let track = format
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or_else(|| "No supported audio track found".to_string())?;

        let track_id = track.id;
        let total_duration = track
            .codec_params
            .time_base
            .zip(track.codec_params.n_frames)
            .map(|(base, frames)| base.calc_time(frames));

        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|e| format!("Codec init error: {e}"))?;

        let decoded = Self::decode_next_packet(&mut *format, &mut *decoder, track_id)
            .map_err(|e| format!("Decode error: {e}"))?;
        let spec = *decoded.spec();
        let buffer = Self::copy_samples(decoded, &spec);

        Ok(Self {
            decoder,
            format,
            track_id,
            current_frame_offset: 0,
            total_duration,
            buffer,
            spec,
        })
    }

    fn copy_samples(decoded: AudioBufferRef<'_>, spec: &SignalSpec) -> SampleBuffer<i16> {
        let mut buffer = SampleBuffer::<i16>::new(decoded.capacity() as u64, *spec);
        buffer.copy_interleaved_ref(decoded);
        buffer
    }

    fn decode_next_packet<'a>(
        format: &mut dyn FormatReader,
        decoder: &'a mut dyn SymphoniaCodecDecoder,
        track_id: u32,
    ) -> Result<AudioBufferRef<'a>, SymphoniaError> {
        let mut decode_errors = 0;
        loop {
            let packet = match format.next_packet() {
                Ok(p) => p,
                Err(e) => return Err(e),
            };
            if packet.track_id() != track_id {
                continue;
            }
            match decoder.decode(&packet) {
                Ok(_decoded) => {
                    let _ = decode_errors;
                    break;
                }
                Err(SymphoniaError::DecodeError(_)) if decode_errors < MAX_DECODE_RETRIES => {
                    decode_errors += 1;
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(decoder.last_decoded())
    }

    fn refine_position(&mut self, seek_res: SeekedTo) -> Result<(), SeekError> {
        let mut samples_to_pass = seek_res.required_ts.saturating_sub(seek_res.actual_ts);
        let packet = loop {
            let candidate = self
                .format
                .next_packet()
                .map_err(|e| SeekError::Other(Box::new(e)))?;
            if candidate.track_id() != self.track_id {
                continue;
            }
            if candidate.dur() > samples_to_pass {
                break candidate;
            }
            samples_to_pass = samples_to_pass.saturating_sub(candidate.dur());
        };

        let mut decode_errors = 0;
        let mut cur_packet = packet;
        loop {
            match self.decoder.decode(&cur_packet) {
                Ok(_) => break,
                Err(SymphoniaError::DecodeError(_)) if decode_errors < MAX_DECODE_RETRIES => {
                    decode_errors += 1;
                    cur_packet = loop {
                        let p = self
                            .format
                            .next_packet()
                            .map_err(|e| SeekError::Other(Box::new(e)))?;
                        if p.track_id() == self.track_id {
                            break p;
                        }
                    };
                }
                Err(e) => return Err(SeekError::Other(Box::new(e))),
            }
        }

        let decoded = self.decoder.last_decoded();
        decoded.spec().clone_into(&mut self.spec);
        self.buffer = Self::copy_samples(decoded, &self.spec);
        let offset = samples_to_pass as usize * self.channels().max(1) as usize;
        self.current_frame_offset = offset.min(self.buffer.samples().len());
        Ok(())
    }
}

impl Iterator for SymphoniaSource {
    type Item = i16;

    #[inline]
    fn next(&mut self) -> Option<i16> {
        if self.current_frame_offset >= self.buffer.len() {
            let decoded =
                Self::decode_next_packet(&mut *self.format, &mut *self.decoder, self.track_id)
                    .ok()?;
            decoded.spec().clone_into(&mut self.spec);
            self.buffer = Self::copy_samples(decoded, &self.spec);
            self.current_frame_offset = 0;
        }
        let sample = *self.buffer.samples().get(self.current_frame_offset)?;
        self.current_frame_offset += 1;
        Some(sample)
    }
}

impl Source for SymphoniaSource {
    #[inline]
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.buffer.samples().len())
    }

    #[inline]
    fn channels(&self) -> u16 {
        self.spec.channels.count() as u16
    }

    #[inline]
    fn sample_rate(&self) -> u32 {
        self.spec.rate
    }

    #[inline]
    fn total_duration(&self) -> Option<Duration> {
        self.total_duration
            .map(|Time { seconds, frac }| Duration::from_secs_f64(seconds as f64 + frac))
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let clamped_pos = match self.total_duration() {
            Some(dur) if pos >= dur => dur.saturating_sub(Duration::from_millis(10)),
            _ => pos,
        };
        let time: Time = clamped_pos.as_secs_f64().into();
        let to_skip = self.current_frame_offset % self.channels().max(1) as usize;

        let seek_res = self
            .format
            .seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time,
                    track_id: Some(self.track_id),
                },
            )
            .or_else(|_| {
                self.format.seek(
                    SeekMode::Coarse,
                    SeekTo::Time {
                        time,
                        track_id: Some(self.track_id),
                    },
                )
            })
            .map_err(|e| SeekError::Other(Box::new(e)))?;

        self.decoder.reset();
        self.refine_position(seek_res)?;
        let len = self.buffer.samples().len();
        self.current_frame_offset = (self.current_frame_offset + to_skip).min(len);
        Ok(())
    }
}

pub struct AudioPlayer {
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
    sink: Option<Sink>,
    volume: f32,
}

impl AudioPlayer {
    pub fn new(volume: f32) -> Result<Self, String> {
        let (stream, stream_handle) =
            OutputStream::try_default().map_err(|e| format!("Audio output init failed: {e}"))?;
        Ok(Self {
            _stream: stream,
            stream_handle,
            sink: None,
            volume: volume.clamp(0.0, 1.0),
        })
    }

    pub fn play(&mut self, path: &Path) -> Result<(), String> {
        self.stop();
        let sink = Sink::try_new(&self.stream_handle)
            .map_err(|e| format!("Failed to create audio sink: {e}"))?;
        sink.set_volume(self.volume);
        match SymphoniaSource::open(path) {
            Ok(source) => {
                sink.append(source);
            }
            Err(_) => {
                let file =
                    File::open(path).map_err(|e| format!("Failed to open audio file: {e}"))?;
                let source =
                    Decoder::new(BufReader::new(file)).map_err(|e| format!("Decode error: {e}"))?;
                sink.append(source);
            }
        }
        sink.play();
        self.sink = Some(sink);
        Ok(())
    }

    pub fn toggle_pause(&self) {
        if let Some(sink) = &self.sink {
            if sink.is_paused() {
                sink.play();
            } else {
                sink.pause();
            }
        }
    }

    pub fn is_paused(&self) -> bool {
        self.sink.as_ref().map(|s| s.is_paused()).unwrap_or(true)
    }

    pub fn is_finished(&self) -> bool {
        self.sink.as_ref().map(|s| s.empty()).unwrap_or(false)
    }

    pub fn position_secs(&self) -> f32 {
        self.sink
            .as_ref()
            .map(|s| s.get_pos().as_secs_f32())
            .unwrap_or(0.0)
    }

    pub fn seek(&self, secs: f32) {
        if let Some(sink) = &self.sink {
            let target = Duration::from_secs_f32(secs.max(0.0));
            let _ = sink.try_seek(target);
        }
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        if let Some(sink) = &self.sink {
            sink.set_volume(self.volume);
        }
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
    }
}
