//! Музыка и звуки «Легенды» без файлов: у каждого трека свой короткий цикл
//! аккордов, у каждого звука свой сигнал, всё синтезировано в WAV при запуске.
//! Какой трек играет и с какой громкостью, решает игра (`Music`), окно только
//! отдаёт громкость плеерам и проигрывает звуки `PlaySfx`.
use bevy::audio::{AudioSource, Volume};
use bevy::prelude::*;
use legenda::{Music, MusicChanged, Play, PlaySfx, Sfx, Track};

const RATE: u32 = 22_050;

const TRACKS: [Track; 5] = [
    Track::Field,
    Track::Village,
    Track::Kurgan,
    Track::Tower,
    Track::Battle,
];
const SOUNDS: [Sfx; 8] = [
    Sfx::Swing,
    Sfx::Hit,
    Sfx::Pickup,
    Sfx::Talk,
    Sfx::Door,
    Sfx::Quest,
    Sfx::LevelUp,
    Sfx::Save,
];

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, load_bank).add_systems(
        Update,
        (start_tracks, mix_music, play_sfx)
            .chain()
            .after(Play::Feedback),
    );
}

#[derive(Resource)]
struct Bank {
    tracks: Vec<(Track, Handle<AudioSource>)>,
    sounds: Vec<(Sfx, Handle<AudioSource>)>,
}

/// Плеер трека: громкость ему каждый кадр ставит `mix_music`.
#[derive(Component)]
struct TrackPlayer(Track);

fn load_bank(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    commands.insert_resource(Bank {
        tracks: TRACKS.iter().map(|&t| (t, sources.add(track(t)))).collect(),
        sounds: SOUNDS.iter().map(|&s| (s, sources.add(sfx(s)))).collect(),
    });
}

/// Первая смена на трек заводит ему плеер по кругу, сначала беззвучный.
fn start_tracks(
    mut commands: Commands,
    mut changes: MessageReader<MusicChanged>,
    bank: Res<Bank>,
    players: Query<&TrackPlayer>,
) {
    for change in changes.read() {
        if players.iter().any(|player| player.0 == change.to) {
            continue;
        }
        if let Some((_, source)) = bank.tracks.iter().find(|(track, _)| *track == change.to) {
            commands.spawn((
                TrackPlayer(change.to),
                AudioPlayer(source.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
            ));
        }
    }
}

fn mix_music(music: Res<Music>, mut players: Query<(&TrackPlayer, &mut AudioSink)>) {
    for (player, mut sink) in &mut players {
        let volume = match (music.track, music.fading) {
            (Some(track), _) if track == player.0 => music.volume,
            (_, Some((track, volume))) if track == player.0 => volume,
            _ => 0.0,
        };
        sink.set_volume(Volume::Linear(volume));
    }
}

fn play_sfx(mut commands: Commands, mut sounds: MessageReader<PlaySfx>, bank: Res<Bank>) {
    for PlaySfx(sound) in sounds.read() {
        if let Some((_, source)) = bank.sounds.iter().find(|(known, _)| known == sound) {
            commands.spawn((AudioPlayer(source.clone()), PlaybackSettings::DESPAWN));
        }
    }
}

/// Цикл аккордов трека: ноты в полутонах от ля первой октавы.
fn track(track: Track) -> AudioSource {
    const C: [i32; 3] = [-9, -5, -2];
    const AM: [i32; 3] = [-12, -9, -5];
    const F: [i32; 3] = [-16, -12, -9];
    const G: [i32; 3] = [-14, -10, -7];
    const D: [i32; 3] = [-7, -3, 0];
    const DM: [i32; 3] = [-19, -16, -12];
    const BB: [i32; 3] = [-23, -19, -16];
    const EM: [i32; 3] = [-17, -14, -10];
    let low = |chord: [i32; 3]| chord.map(|note| note - 12);
    match track {
        Track::Field => chords(&[C, AM, F, G], 0.9, triangle),
        Track::Village => chords(&[G, C, D, G, C, G, D, G], 0.45, triangle),
        Track::Kurgan => chords(&[low(AM), low(DM), low(EM), low(AM)], 1.2, triangle),
        Track::Tower => chords(&[DM, BB, low(C), low(AM)], 1.0, triangle),
        Track::Battle => chords(&[AM, AM, F, G, AM, AM, G, EM], 0.25, square),
    }
}

/// Короткий сигнал события.
fn sfx(sound: Sfx) -> AudioSource {
    match sound {
        Sfx::Swing => noise(0.12),
        Sfx::Hit => glide(220.0, 70.0, 0.15, square),
        Sfx::Pickup => arpeggio(&[3, 10], 0.07),
        Sfx::Talk => glide(520.0, 560.0, 0.06, triangle),
        Sfx::Door => glide(160.0, 110.0, 0.25, triangle),
        Sfx::Quest => arpeggio(&[3, 7, 10, 15], 0.1),
        Sfx::LevelUp => arpeggio(&[0, 4, 7, 12], 0.08),
        Sfx::Save => arpeggio(&[15, 15], 0.07),
    }
}

/// Частота полутона `note` от ля первой октавы.
fn pitch(note: i32) -> f32 {
    440.0 * 2f32.powf(note as f32 / 12.0)
}

/// Треугольная волна по фазе в периодах.
fn triangle(phase: f32) -> f32 {
    4.0 * (phase - (phase + 0.5).floor()).abs() - 1.0
}

fn square(phase: f32) -> f32 {
    if phase.fract() < 0.5 { 0.5 } else { -0.5 }
}

/// Каждый аккорд звучит `beat` секунд с мягким входом и выходом, поэтому шов
/// цикла не щёлкает.
fn chords(progression: &[[i32; 3]], beat: f32, wave: fn(f32) -> f32) -> AudioSource {
    let count = (beat * RATE as f32) as usize;
    let samples = progression.iter().flat_map(|chord| {
        (0..count).map(move |index| {
            let t = index as f32 / RATE as f32;
            let envelope = (t / 0.02).min(1.0) * ((beat - t) / 0.05).clamp(0.0, 1.0);
            let sum: f32 = chord.iter().map(|&note| wave(pitch(note) * t)).sum();
            sum / 3.0 * envelope * 0.5
        })
    });
    source(samples)
}

/// Тон, который скользит от `from` к `to` герцам и гаснет.
fn glide(from: f32, to: f32, seconds: f32, wave: fn(f32) -> f32) -> AudioSource {
    let count = (seconds * RATE as f32) as usize;
    let mut phase = 0.0;
    source((0..count).map(move |index| {
        let k = index as f32 / count as f32;
        phase += (from + (to - from) * k) / RATE as f32;
        wave(phase) * (1.0 - k) * 0.6
    }))
}

/// Ноты по очереди, каждая `step` секунд и гаснет к концу.
fn arpeggio(notes: &[i32], step: f32) -> AudioSource {
    let count = (step * RATE as f32) as usize;
    let samples = notes.iter().flat_map(|&note| {
        (0..count).map(move |index| {
            let k = index as f32 / count as f32;
            triangle(pitch(note) * index as f32 / RATE as f32) * (1.0 - k) * 0.6
        })
    });
    source(samples)
}

/// Шум, который гаснет: свист замаха.
fn noise(seconds: f32) -> AudioSource {
    let count = (seconds * RATE as f32) as usize;
    let mut seed = 0x2545_f491u32;
    source((0..count).map(move |index| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let fade = 1.0 - index as f32 / count as f32;
        (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * fade * fade * 0.5
    }))
}

fn source(samples: impl Iterator<Item = f32>) -> AudioSource {
    let pcm: Vec<i16> = samples
        .map(|sample| (sample.clamp(-1.0, 1.0) * 12_000.0) as i16)
        .collect();
    AudioSource {
        bytes: wav(&pcm).into(),
    }
}

/// Моно 16 бит в оболочке WAV, как у звуков «Нашествия».
fn wav(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_track_and_sound_is_a_valid_wav() {
        for bytes in TRACKS
            .map(|t| track(t).bytes)
            .into_iter()
            .chain(SOUNDS.map(|s| sfx(s).bytes))
        {
            assert_eq!(&bytes[..4], b"RIFF");
            let data_len = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
            assert!(data_len > 0);
            assert_eq!(bytes.len(), 44 + data_len);
        }
    }
}
