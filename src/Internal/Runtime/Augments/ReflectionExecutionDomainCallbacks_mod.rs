use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Runtime+Augments+ReflectionExecutionDomainCallbacks")]
cordl_type! {
    #[il2cpp("Internal.Runtime.Augments", "ReflectionExecutionDomainCallbacks", feature = "Internal+Runtime+Augments+ReflectionExecutionDomainCallbacks")]
    class ReflectionExecutionDomainCallbacks: __il::Il2CppObject {
        methods {
            inst fn CreateMissingMetadataException(attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
