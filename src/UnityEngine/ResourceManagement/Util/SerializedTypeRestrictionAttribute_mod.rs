use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+SerializedTypeRestrictionAttribute"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "SerializedTypeRestrictionAttribute", feature = "UnityEngine+ResourceManagement+Util+SerializedTypeRestrictionAttribute")]
    class SerializedTypeRestrictionAttribute: crate::System::Attribute {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
