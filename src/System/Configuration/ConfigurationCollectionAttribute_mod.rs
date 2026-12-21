use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Configuration+ConfigurationCollectionAttribute")]
cordl_type! {
    #[il2cpp("System.Configuration", "ConfigurationCollectionAttribute", feature = "System+Configuration+ConfigurationCollectionAttribute")]
    class ConfigurationCollectionAttribute: crate::System::Attribute {
        methods {
            ctor fn New(itemType: __il::Gc<crate::System::Type>);
            inst fn _ctor(itemType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
