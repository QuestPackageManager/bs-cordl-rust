use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+IgnoreAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "IgnoreAttribute", feature = "UnityEngine+Bindings+IgnoreAttribute")]
    class IgnoreAttribute: crate::System::Attribute {
        fields {
            pub _DoesNotContributeToSize_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_DoesNotContributeToSize(value: bool);
        }
    }
}
