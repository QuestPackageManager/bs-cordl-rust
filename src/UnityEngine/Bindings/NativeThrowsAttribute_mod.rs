use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+NativeThrowsAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "NativeThrowsAttribute", feature = "UnityEngine+Bindings+NativeThrowsAttribute")]
    class NativeThrowsAttribute: crate::System::Attribute {
        fields {
            pub _ThrowsException_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_ThrowsException(value: bool);
        }
    }
}
