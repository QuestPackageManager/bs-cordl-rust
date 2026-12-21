use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Scripting+RequiredMemberAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Scripting", "RequiredMemberAttribute", feature = "UnityEngine+Scripting+RequiredMemberAttribute")]
    class RequiredMemberAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
