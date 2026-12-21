use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+OptionalFieldAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "OptionalFieldAttribute", feature = "System+Runtime+Serialization+OptionalFieldAttribute")]
    class OptionalFieldAttribute: crate::System::Attribute {
        fields {
            pub versionAdded: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_VersionAdded(value: i32);
        }
    }
}
