//! The graphics card between Slint and the drawing core: opens it for Slint's FemtoVG
//! renderer on wgpu, finds it again in a window, and shows the core's textures as images.
#![cfg_attr(not(feature = "gpu"), allow(dead_code))]

pub(crate) use crate::draw::gpu::Card;
use crate::draw::gpu::now;
use slint::wgpu_30::wgpu::*;

/// The card a rendering notifier is told about, if it is one we can draw with.
pub(crate) fn card(api: &slint::GraphicsAPI) -> Option<Card> {
    match api {
        slint::GraphicsAPI::WGPU30 { device, queue, .. } => Some(Card { device: device.clone(), queue: queue.clone() }),
        _ => None,
    }
}

/// The picture as an image for Slint.
pub(crate) fn image(texture: &Texture) -> slint::Image {
    slint::Image::try_from(texture.clone()).unwrap_or_default()
}

/// A graphics card and its device, ready for Slint to draw all windows with; `None` when
/// there is none, or it does not start. Slint would find that out only when the window
/// opens, too late to take the CPU instead.
#[cfg_attr(not(all(windows, feature = "windows")), allow(dead_code))]
pub(crate) fn open(backends: Backends, cpu: bool) -> Option<slint::wgpu_30::WGPUConfiguration> {
    use slint::wgpu_30::{WGPUConfiguration, WGPUSettings};
    let of = WGPUSettings::default();
    let instance = Instance::new(InstanceDescriptor {
        backends,
        flags: of.instance_flags,
        backend_options: of.backend_options,
        memory_budget_thresholds: of.instance_memory_budget_thresholds,
        display: None,
    });
    let adapter = now(instance.request_adapter(&RequestAdapterOptions { power_preference: of.power_preference, ..Default::default() }))?.ok()?;
    // Windows has a card that is really the CPU; the software renderer is faster. `cpu` takes it all the same.
    if adapter.get_info().device_type == DeviceType::Cpu && !cpu {
        return None;
    }
    let (device, queue) = now(adapter.request_device(&DeviceDescriptor {
        label: Some("cino-ui"),
        required_features: adapter.features() - Features::all_experimental_mask(),
        required_limits: adapter.limits(),
        memory_hints: of.device_memory_hints,
        ..Default::default()
    }))?
    .ok()?;
    // Slint keeps the card until the thread ends. By then Windows has shut the driver down,
    // and letting go of it ends the program with an error, so Windows takes it back itself.
    std::mem::forget((instance.clone(), adapter.clone(), device.clone(), queue.clone()));
    Some(WGPUConfiguration::Manual { instance, adapter, device, queue })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Letting go of the card is left to the system, see `open`.
    #[test]
    fn the_card_outlives_what_slint_keeps_of_it() {
        let backends = if cfg!(windows) { Backends::DX12 } else { Backends::PRIMARY };
        let Some(slint::wgpu_30::WGPUConfiguration::Manual { device, .. }) = open(backends, true) else {
            println!("no card here, not even a computed one");
            return;
        };
        let kept = std::sync::Arc::new(());
        let held = kept.clone();
        device.set_device_lost_callback(move |_, _| drop(held.clone()));
        drop(device);
        assert_eq!(std::sync::Arc::strong_count(&kept), 2, "the device is gone with its last user");
    }
}
