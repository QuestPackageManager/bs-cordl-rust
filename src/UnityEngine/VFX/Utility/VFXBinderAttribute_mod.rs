use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXBinderAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXBinderAttribute", feature = "UnityEngine+VFX+Utility+VFXBinderAttribute")]
    class VFXBinderAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub MenuPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(menuPath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(menuPath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
