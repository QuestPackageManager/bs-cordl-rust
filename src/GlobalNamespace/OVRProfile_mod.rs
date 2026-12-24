use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRProfile")]
cordl_type! {
    #[il2cpp("", "OVRProfile", feature = "OVRProfile")]
    class OVRProfile: crate::UnityEngine::Object, marker = UnityObject {
        types {
            #[cfg(feature = "OVRProfile+State")]
            pub State = crate::GlobalNamespace::OVRProfile_State;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_eyeDepth() -> f32;
            inst fn get_eyeHeight() -> f32;
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ipd() -> f32;
            inst fn get_locale() -> __il::Gc<__il::Il2CppString>;
            inst fn get_neckHeight() -> f32;
            inst fn get_state() -> crate::GlobalNamespace::OVRProfile_State;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRProfile+State")]
cordl_type! {
    #[il2cpp("", "OVRProfile/State")]
    enum OVRProfile_State: i32 {
        ERROR = 3i32,
        LOADING = 1i32,
        NOT_TRIGGERED = 0i32,
        READY = 2i32,
    }
}
