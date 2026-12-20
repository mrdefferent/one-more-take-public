use super::*;
use bevy::audio::{AudioSinkPlayback, Volume};
use std::collections::HashMap;
#[derive(Component)]
pub(super) struct Voice(usize);
pub(super) fn mix(
    _thread: NonSend<Chapter>,
    mut cmds: Commands,
    mut sources: ResMut<Assets<AudioSource>>,
    mut bank: Local<HashMap<usize, Handle<AudioSource>>>,
    mut voices: Query<(Entity, &Voice, Option<&mut AudioSink>)>,
) {
    use b::AudioCommand::*;
    b::FRAME.with_borrow_mut(|f| {
        let mut pending = Vec::new();
        for op in f.sounds.drain(..) {
            match op {
                Play(bytes, p) => {
                    let id = bytes.as_ptr() as usize;
                    let clip = bank
                        .entry(id)
                        .or_insert_with(|| sources.add(AudioSource { bytes }))
                        .clone();
                    let settings = if p.looped {
                        PlaybackSettings::LOOP
                    } else {
                        PlaybackSettings::DESPAWN
                    };
                    pending.push((id, clip, settings.with_volume(Volume::Linear(p.volume))));
                }
                Stop(id) => {
                    pending.retain(|(k, _, _)| *k != id);
                    for (e, v, _) in &voices {
                        if v.0 == id {
                            cmds.entity(e).try_despawn();
                        }
                    }
                }
                Gain(id, g) => {
                    for (k, _, s) in &mut pending {
                        if *k == id {
                            s.volume = Volume::Linear(g)
                        }
                    }
                    for (_, v, s) in &mut voices {
                        if v.0 == id {
                            if let Some(mut s) = s {
                                s.set_volume(Volume::Linear(g))
                            }
                        }
                    }
                }
            }
        }
        for (id, clip, settings) in pending {
            cmds.spawn((Voice(id), AudioPlayer::new(clip), settings));
        }
    })
}
