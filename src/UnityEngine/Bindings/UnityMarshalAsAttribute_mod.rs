use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+UnityMarshalAsAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "UnityMarshalAsAttribute", feature = "UnityEngine+Bindings+UnityMarshalAsAttribute")]
    class UnityMarshalAsAttribute: crate::System::Attribute {
        fields {
            pub _NativeType_k__BackingField: crate::UnityEngine::Bindings::NativeType,
        }
        methods {
            ctor fn New(nativeType: crate::UnityEngine::Bindings::NativeType);
            inst fn _ctor(nativeType: crate::UnityEngine::Bindings::NativeType) = ".ctor";
        }
    }
}
