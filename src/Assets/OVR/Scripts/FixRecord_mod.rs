use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Assets+OVR+Scripts+FixRecord")]
cordl_type! {
    #[il2cpp("Assets.OVR.Scripts", "FixRecord", feature = "Assets+OVR+Scripts+FixRecord")]
    class FixRecord: crate::Assets::OVR::Scripts::Record {
        fields {
            pub fixMethod: __il::Gc<crate::Assets::OVR::Scripts::FixMethodDelegate>,
            pub targetObject: __il::Gc<crate::UnityEngine::Object>,
            pub buttonNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub editModeRequired: bool,
            pub complete: bool,
        }
        methods {
            ctor fn New(order: i32, cat: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>, fix: __il::Gc<crate::Assets::OVR::Scripts::FixMethodDelegate>, target: __il::Gc<crate::UnityEngine::Object>, editRequired: bool, buttons: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(order: i32, cat: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>, fix: __il::Gc<crate::Assets::OVR::Scripts::FixMethodDelegate>, target: __il::Gc<crate::UnityEngine::Object>, editRequired: bool, buttons: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
