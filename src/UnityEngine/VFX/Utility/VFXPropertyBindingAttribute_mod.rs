use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXPropertyBindingAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXPropertyBindingAttribute", feature = "UnityEngine+VFX+Utility+VFXPropertyBindingAttribute")]
    class VFXPropertyBindingAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub EditorTypes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(editorTypes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(editorTypes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
