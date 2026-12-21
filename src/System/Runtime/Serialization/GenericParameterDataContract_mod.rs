use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+GenericParameterDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "GenericParameterDataContract", feature = "System+Runtime+Serialization+GenericParameterDataContract")]
    class GenericParameterDataContract: crate::System::Runtime::Serialization::DataContract {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::GenericParameterDataContract_GenericParameterDataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+GenericParameterDataContract+GenericParameterDataContractCriticalHelper")]
            pub GenericParameterDataContractCriticalHelper = crate::System::Runtime::Serialization::GenericParameterDataContract_GenericParameterDataContractCriticalHelper;
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(4) fn get_IsBuiltInDataContract() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+GenericParameterDataContract+GenericParameterDataContractCriticalHelper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "GenericParameterDataContract/GenericParameterDataContractCriticalHelper", feature = "System+Runtime+Serialization+GenericParameterDataContract+GenericParameterDataContractCriticalHelper")]
    class GenericParameterDataContract_GenericParameterDataContractCriticalHelper: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper {
        fields {
            pub parameterPosition: i32,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
