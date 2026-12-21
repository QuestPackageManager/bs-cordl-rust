use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusRichPresencePlatformHandler")]
cordl_type! {
    #[il2cpp("", "OculusRichPresencePlatformHandler", feature = "OculusRichPresencePlatformHandler")]
    class OculusRichPresencePlatformHandler: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IRichPresencePlatformHandler,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn SetPresence(richPresenceData: __il::Gc<crate::GlobalNamespace::IRichPresenceData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
