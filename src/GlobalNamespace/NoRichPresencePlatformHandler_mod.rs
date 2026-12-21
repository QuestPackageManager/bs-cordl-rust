use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoRichPresencePlatformHandler")]
cordl_type! {
    #[il2cpp("", "NoRichPresencePlatformHandler", feature = "NoRichPresencePlatformHandler")]
    class NoRichPresencePlatformHandler: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IRichPresencePlatformHandler,
        }
        fields {
            pub _currentPresenceApiName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn SetPresence(richPresenceData: __il::Gc<crate::GlobalNamespace::IRichPresenceData>);
            inst fn _ctor() = ".ctor";
            inst fn get_currentPresenceApiName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_currentPresenceApiName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
