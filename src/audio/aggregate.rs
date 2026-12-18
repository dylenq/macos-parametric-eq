use super::tap::Tap;
use objc2::Message;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_audio::{
    AudioHardwareCreateAggregateDevice, AudioHardwareDestroyAggregateDevice, AudioObjectID,
    kAudioAggregateDeviceClockDeviceKey, kAudioAggregateDeviceIsPrivateKey,
    kAudioAggregateDeviceIsStackedKey, kAudioAggregateDeviceMainSubDeviceKey,
    kAudioAggregateDeviceNameKey, kAudioAggregateDeviceSubDeviceListKey,
    kAudioAggregateDeviceTapAutoStartKey, kAudioAggregateDeviceTapListKey,
    kAudioAggregateDeviceUIDKey, kAudioSubDeviceUIDKey, kAudioSubTapDriftCompensationKey,
    kAudioSubTapUIDKey,
};
use objc2_core_foundation::CFDictionary;
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, NSUUID, ns_string};
use std::ffi::CStr;
use std::ptr::NonNull;

fn any<T: Message>(object: Retained<T>) -> Retained<AnyObject> {
    unsafe { Retained::cast_unchecked(object) }
}

fn key(key: &CStr) -> Retained<NSString> {
    NSString::from_str(key.to_str().unwrap())
}

fn dictionary(entries: Vec<(&CStr, Retained<AnyObject>)>) -> Retained<NSDictionary<NSString, AnyObject>> {
    let (keys, objects): (Vec<_>, Vec<_>) = entries.into_iter().map(|(k, object)| (key(k), object)).unzip();
    let keys: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    NSDictionary::from_retained_objects(&keys, &objects)
}

/// A private aggregate device that pairs the real output device (clock source) with the
/// tap as its input, so one IOProc can read the tap and write to the hardware.
pub struct Aggregate {
    pub id: AudioObjectID,
}

impl Aggregate {
    /// `composition` is the output's own when the output is an aggregate device, from
    /// `devices::aggregate_composition`.
    pub fn new(
        output_uid: &NSString,
        composition: Option<&NSDictionary<NSString, AnyObject>>,
        tap: &Tap,
    ) -> Result<Aggregate, String> {
        let description = description(output_uid, composition, &tap.uid);
        // NSDictionary is toll-free bridged to CFDictionary.
        let description: &CFDictionary =
            unsafe { &*(Retained::as_ptr(&description) as *const CFDictionary) };
        let mut id: AudioObjectID = 0;
        let status =
            unsafe { AudioHardwareCreateAggregateDevice(description, NonNull::from(&mut id)) };
        if status != 0 || id == 0 {
            return Err(format!("could not create the aggregate device (error {status})"));
        }
        Ok(Aggregate { id })
    }
}

/// What the aggregate is made of. Its output is the output device itself, which is also its
/// clock. An output that is an aggregate device of its own, made in Audio MIDI Setup, can't
/// go inside ours: Core Audio does not nest aggregates, and ours would have no outputs at
/// all. Its devices, in their order, its clock and its stacking (a Multi-Output Device is
/// stacked) are copied instead, so ours has the same output streams.
fn description(
    output_uid: &NSString,
    composition: Option<&NSDictionary<NSString, AnyObject>>,
    tap_uid: &NSString,
) -> Retained<NSDictionary<NSString, AnyObject>> {
    let yes = || any(NSNumber::new_bool(true));
    let no = || any(NSNumber::new_bool(false));
    let copied = |k: &CStr| composition.and_then(|c| c.objectForKey(&key(k)));

    let (sub_devices, main) = match copied(kAudioAggregateDeviceSubDeviceListKey) {
        Some(list) => (list, copied(kAudioAggregateDeviceMainSubDeviceKey)),
        None => {
            let device = dictionary(vec![(kAudioSubDeviceUIDKey, any(output_uid.retain()))]);
            (any(NSArray::from_retained_slice(&[device])), Some(any(output_uid.retain())))
        }
    };
    let sub_tap = dictionary(vec![
        (kAudioSubTapUIDKey, any(tap_uid.retain())),
        (kAudioSubTapDriftCompensationKey, yes()),
    ]);
    let mut entries = vec![
        (kAudioAggregateDeviceNameKey, any(ns_string!("EQ").retain())),
        (kAudioAggregateDeviceUIDKey, any(NSUUID::new().UUIDString())),
        (kAudioAggregateDeviceIsPrivateKey, yes()),
        (
            kAudioAggregateDeviceIsStackedKey,
            copied(kAudioAggregateDeviceIsStackedKey).unwrap_or_else(no),
        ),
        (kAudioAggregateDeviceTapAutoStartKey, yes()),
        (kAudioAggregateDeviceSubDeviceListKey, sub_devices),
        (
            kAudioAggregateDeviceTapListKey,
            any(NSArray::from_retained_slice(&[sub_tap])),
        ),
    ];
    if let Some(main) = main {
        entries.push((kAudioAggregateDeviceMainSubDeviceKey, main));
    }
    if let Some(clock) = copied(kAudioAggregateDeviceClockDeviceKey) {
        entries.push((kAudioAggregateDeviceClockDeviceKey, clock));
    }
    dictionary(entries)
}

impl Drop for Aggregate {
    fn drop(&mut self) {
        unsafe { AudioHardwareDestroyAggregateDevice(self.id) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::devices;

    fn get(description: &NSDictionary<NSString, AnyObject>, k: &CStr) -> Option<Retained<AnyObject>> {
        description.objectForKey(&key(k))
    }

    /// Equal by their text. (`isEqual:` fails objc2's debug type check on Swift's strings.)
    fn same(a: Option<Retained<AnyObject>>, b: &AnyObject) -> bool {
        let text = |o: &AnyObject| -> Retained<NSString> { unsafe { objc2::msg_send![o, description] } };
        a.is_some_and(|a| text(&a).to_string() == text(b).to_string())
    }

    fn device(uid: &str) -> Retained<NSDictionary<NSString, AnyObject>> {
        dictionary(vec![(kAudioSubDeviceUIDKey, any(NSString::from_str(uid)))])
    }

    #[test]
    fn an_output_device_is_the_aggregates_only_device() {
        let d = description(ns_string!("speakers"), None, ns_string!("tap"));
        let list = NSArray::from_retained_slice(&[device("speakers")]);
        assert!(same(get(&d, kAudioAggregateDeviceSubDeviceListKey), &list));
        assert!(same(get(&d, kAudioAggregateDeviceMainSubDeviceKey), ns_string!("speakers")));
        assert!(same(get(&d, kAudioAggregateDeviceIsStackedKey), &NSNumber::new_bool(false)));
        assert!(get(&d, kAudioAggregateDeviceClockDeviceKey).is_none());
    }

    #[test]
    fn an_aggregate_output_is_copied_not_nested() {
        // A user's aggregate as Core Audio describes it: two devices, the second the clock,
        // stacked like a Multi-Output Device.
        let user = dictionary(vec![
            (kAudioAggregateDeviceUIDKey, any(NSString::from_str("user-aggregate"))),
            (kAudioAggregateDeviceIsPrivateKey, any(NSNumber::new_bool(false))),
            (
                kAudioAggregateDeviceSubDeviceListKey,
                any(NSArray::from_retained_slice(&[device("dac"), device("interface")])),
            ),
            (kAudioAggregateDeviceMainSubDeviceKey, any(NSString::from_str("interface"))),
            (kAudioAggregateDeviceClockDeviceKey, any(NSString::from_str("interface"))),
            (kAudioAggregateDeviceIsStackedKey, any(NSNumber::new_bool(true))),
        ]);
        let d = description(ns_string!("user-aggregate"), Some(&user), ns_string!("tap"));
        for k in [
            kAudioAggregateDeviceSubDeviceListKey,
            kAudioAggregateDeviceMainSubDeviceKey,
            kAudioAggregateDeviceClockDeviceKey,
            kAudioAggregateDeviceIsStackedKey,
        ] {
            assert!(same(get(&d, k), &get(&user, k).unwrap()), "{k:?} is copied");
        }
        // Ours stays private, with its own UID, and has the tap.
        assert!(same(get(&d, kAudioAggregateDeviceIsPrivateKey), &NSNumber::new_bool(true)));
        assert!(!same(get(&d, kAudioAggregateDeviceUIDKey), ns_string!("user-aggregate")));
        assert!(get(&d, kAudioAggregateDeviceTapListKey).is_some());
    }

    /// A private aggregate of the built-in speakers and microphone, as a user might make.
    fn user_aggregate(stacked: bool) -> AudioObjectID {
        let description = dictionary(vec![
            (kAudioAggregateDeviceNameKey, any(ns_string!("EQ test aggregate").retain())),
            (kAudioAggregateDeviceUIDKey, any(NSUUID::new().UUIDString())),
            (kAudioAggregateDeviceMainSubDeviceKey, any(ns_string!("BuiltInSpeakerDevice").retain())),
            (kAudioAggregateDeviceIsPrivateKey, any(NSNumber::new_bool(true))),
            (kAudioAggregateDeviceIsStackedKey, any(NSNumber::new_bool(stacked))),
            (
                kAudioAggregateDeviceSubDeviceListKey,
                any(NSArray::from_retained_slice(&[
                    device("BuiltInSpeakerDevice"),
                    device("BuiltInMicrophoneDevice"),
                ])),
            ),
        ]);
        let description: &CFDictionary =
            unsafe { &*(Retained::as_ptr(&description) as *const CFDictionary) };
        let mut id: AudioObjectID = 0;
        let status = unsafe { AudioHardwareCreateAggregateDevice(description, NonNull::from(&mut id)) };
        assert_eq!(status, 0, "could not create the test aggregate");
        id
    }

    /// Nothing is played, and the default output stays as it is.
    #[test]
    #[ignore = "needs built-in speakers and microphone and audio capture permission; run with --ignored"]
    fn an_aggregate_output_keeps_its_streams() {
        let streams = |id| devices::output_formats(id).iter().map(|f| f.mChannelsPerFrame).collect::<Vec<_>>();
        for stacked in [false, true] {
            let user = user_aggregate(stacked);
            let uid = devices::device_uid(user).unwrap();
            let composition = devices::aggregate_composition(user).expect("the aggregate is recognised");
            let is_stacked = get(&composition, kAudioAggregateDeviceIsStackedKey);
            assert!(same(is_stacked, &NSNumber::new_bool(stacked)), "stacking is read");
            println!("aggregate of: {}", devices::sub_device_names(user).join(", "));
            let tap = Tap::new(&uid, 0).expect("tap");
            let ours = Aggregate::new(&uid, Some(&composition), &tap).expect("aggregate");
            let inputs = devices::input_streams(ours.id);
            println!(
                "stacked {stacked}: user {:?}, ours {:?}, ours in {inputs:?}",
                streams(user),
                streams(ours.id)
            );
            assert!(!streams(user).is_empty());
            assert_eq!(streams(ours.id), streams(user));
            // The IOProc reads only the last input stream, and expects the tap's stereo there.
            assert_eq!(inputs.last(), Some(&2), "the tap is the last input");
            drop(ours);
            drop(tap);
            unsafe { AudioHardwareDestroyAggregateDevice(user) };
        }
    }
}
