use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ChannelMixer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ChannelMixer", feature = "UnityEngine+Rendering+Universal+ChannelMixer")]
    class ChannelMixer: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub redOutRedIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub redOutGreenIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub redOutBlueIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub greenOutRedIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub greenOutGreenIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub greenOutBlueIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub blueOutRedIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub blueOutGreenIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub blueOutBlueIn: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
