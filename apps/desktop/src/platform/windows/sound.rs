//! Volume of the computer, of its microphone and of each app, with Core Audio.
use super::{apps::{Program, program}, taken, use_com};
use crate::ports::{Loudness, Named, Refusal, Sound};
use std::ptr;
use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::{AudioSessionStateActive, DEVICE_STATE_ACTIVE, EDataFlow, ERole, Endpoints::IAudioEndpointVolume, IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, eCapture, eCommunications, eConsole, eMultimedia, eRender},
        System::Com::{CLSCTX_ALL, CoCreateInstance, STGM_READ},
    },
    core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, Result, interface},
};

const POLICY: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// Changes the default output. Windows has no documented way; this one is the same since Windows 7 and the one its own panel uses.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn get_mix_format(&self) -> HRESULT;
    fn get_device_format(&self) -> HRESULT;
    fn reset_device_format(&self) -> HRESULT;
    fn set_device_format(&self) -> HRESULT;
    fn get_processing_period(&self) -> HRESULT;
    fn set_processing_period(&self) -> HRESULT;
    fn get_share_mode(&self) -> HRESULT;
    fn set_share_mode(&self) -> HRESULT;
    fn get_property_value(&self) -> HRESULT;
    fn set_property_value(&self) -> HRESULT;
    fn set_default_endpoint(&self, device: PCWSTR, role: ERole) -> HRESULT;
}

/// Core Audio.
pub struct Audio;

fn devices() -> Result<IMMDeviceEnumerator> {
    use_com();
    // SAFETY: a class of Windows, on a thread that uses COM.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn volume(flow: EDataFlow) -> Result<IAudioEndpointVolume> {
    // SAFETY: plain calls to objects of COM that this function owns.
    unsafe { devices()?.GetDefaultAudioEndpoint(flow, eConsole)?.Activate(CLSCTX_ALL, None) }
}

fn is_muted(flow: EDataFlow) -> Result<bool> {
    // SAFETY: as above.
    unsafe { volume(flow)?.GetMute() }.map(|muted| muted.as_bool())
}

fn mute(flow: EDataFlow, on: bool) -> Result<()> {
    // SAFETY: nobody needs to know who changed it, so the context may be null.
    unsafe { volume(flow)?.SetMute(on, ptr::null()) }
}

fn loudness() -> Result<Loudness> {
    // SAFETY: as above.
    let level = unsafe { volume(eRender)?.GetMasterVolumeLevelScalar()? };
    Ok(Loudness { level: f64::from(level), is_muted: is_muted(eRender)? })
}

fn described(device: &IMMDevice) -> Result<Named> {
    // SAFETY: the texts are copied and freed by `taken`; the property frees itself.
    unsafe {
        let id = taken(device.GetId()?);
        let name = device.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
        Ok(Named { id, name })
    }
}

fn outputs() -> Result<Vec<Named>> {
    // SAFETY: plain calls to objects of COM that this function owns.
    unsafe {
        let all = devices()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        Ok((0..all.GetCount()?).filter_map(|index| described(&all.Item(index).ok()?).ok()).collect())
    }
}

fn output() -> Result<String> {
    // SAFETY: the text is copied and freed by `taken`.
    unsafe { Ok(taken(devices()?.GetDefaultAudioEndpoint(eRender, eConsole)?.GetId()?)) }
}

fn use_output(id: &str) -> Result<()> {
    use_com();
    let id = HSTRING::from(id);
    // SAFETY: the order of the functions above is the one of the interface, and `id` outlives the calls.
    unsafe {
        let policy: IPolicyConfig = CoCreateInstance(&POLICY, None, CLSCTX_ALL)?;
        [eConsole, eMultimedia, eCommunications].into_iter().try_for_each(|role| policy.set_default_endpoint(PCWSTR(id.as_ptr()), role).ok())
    }
}

/// Apps with sound on the default output, once per process.
fn sources() -> Result<Vec<(Program, IAudioSessionControl2)>> {
    // SAFETY: plain calls to objects of COM that this function owns.
    unsafe {
        let manager: IAudioSessionManager2 = devices()?.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let all = manager.GetSessionEnumerator()?;
        let one = |index| {
            let control: IAudioSessionControl2 = all.GetSession(index).ok()?.cast().ok()?;
            Some((program(control.GetProcessId().ok().filter(|id| *id != 0)?)?, control))
        };
        Ok((0..all.GetCount()?).filter_map(one).collect())
    }
}

fn set_app_level(id: &str, level: f64) -> Result<bool> {
    let mut is_done = false;
    for (_, control) in sources()?.into_iter().filter(|(app, _)| app.id == id) {
        // SAFETY: nobody needs to know who changed it, so the context may be null.
        unsafe { control.cast::<ISimpleAudioVolume>()?.SetMasterVolume(level.clamp(0.0, 1.0) as f32, ptr::null())? };
        is_done = true;
    }
    Ok(is_done)
}

impl Sound for Audio {
    fn loudness(&self) -> Option<Loudness> {
        loudness().ok()
    }
    fn set_level(&self, level: f64) -> std::result::Result<(), Refusal> {
        // SAFETY: nobody needs to know who changed it, so the context may be null.
        unsafe { volume(eRender)?.SetMasterVolumeLevelScalar(level.clamp(0.0, 1.0) as f32, ptr::null())? };
        Ok(())
    }
    fn mute(&self, on: bool) -> std::result::Result<(), Refusal> {
        Ok(mute(eRender, on)?)
    }
    fn is_microphone_muted(&self) -> Option<bool> {
        is_muted(eCapture).ok()
    }
    fn mute_microphone(&self, on: bool) -> std::result::Result<(), Refusal> {
        Ok(mute(eCapture, on)?)
    }
    fn outputs(&self) -> Vec<Named> {
        outputs().unwrap_or_default()
    }
    fn output(&self) -> Option<String> {
        output().ok()
    }
    fn use_output(&self, id: &str) -> std::result::Result<(), Refusal> {
        Ok(use_output(id)?)
    }
    fn apps(&self) -> Vec<Named> {
        // SAFETY: a plain call to an object of COM that lives here.
        let sounding = sources().unwrap_or_default().into_iter().filter(|(_, control)| unsafe { control.GetState() }.is_ok_and(|state| state == AudioSessionStateActive));
        let mut apps: Vec<_> = sounding.map(|(app, _)| Named { id: app.id, name: app.name }).collect();
        apps.sort_by(|one, other| one.id.cmp(&other.id));
        apps.dedup_by(|one, other| one.id == other.id);
        apps
    }
    fn set_app_level(&self, id: &str, level: f64) -> std::result::Result<(), Refusal> {
        if set_app_level(id, level)? { Ok(()) } else { Err(Refusal::Failed) }
    }
}
