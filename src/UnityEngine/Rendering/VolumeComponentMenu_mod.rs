use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeComponentMenu")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeComponentMenu", feature = "UnityEngine+Rendering+VolumeComponentMenu")]
    class VolumeComponentMenu: crate::System::Attribute {
        fields {
            pub menu: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(menu: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(menu: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
