use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+XRPassUniversal")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "XRPassUniversal", feature = "UnityEngine+Rendering+Universal+XRPassUniversal")]
    class XRPassUniversal: crate::UnityEngine::Experimental::Rendering::XRPass, fields_at = 0x744 {
        fields {
            pub _isLateLatchEnabled_k__BackingField: bool,
            pub _canMarkLateLatch_k__BackingField: bool,
            pub _hasMarkedLateLatch_k__BackingField: bool,
            pub _canFoveateIntermediatePasses_k__BackingField: bool,
        }
        methods {
            static fn Create(createInfo: crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo) -> __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>;
            ctor fn New();
            virtual(4) fn Release();
            inst fn _ctor() = ".ctor";
            inst fn get_canFoveateIntermediatePasses() -> bool;
            inst fn get_canMarkLateLatch() -> bool;
            inst fn get_hasMarkedLateLatch() -> bool;
            inst fn get_isLateLatchEnabled() -> bool;
            inst fn set_canFoveateIntermediatePasses(value: bool);
            inst fn set_canMarkLateLatch(value: bool);
            inst fn set_hasMarkedLateLatch(value: bool);
            inst fn set_isLateLatchEnabled(value: bool);
        }
    }
}
