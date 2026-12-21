use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+CreatePropertyAttribute")]
cordl_type! {
    #[il2cpp("Unity.Properties", "CreatePropertyAttribute", feature = "Unity+Properties+CreatePropertyAttribute")]
    class CreatePropertyAttribute: crate::UnityEngine::Scripting::RequiredMemberAttribute {
        fields {
            pub _ReadOnly_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ReadOnly() -> bool;
            inst fn set_ReadOnly(value: bool);
        }
    }
}
