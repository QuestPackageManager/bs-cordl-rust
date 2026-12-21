use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.ConstrainedExecution", "ReliabilityContractAttribute", feature = "System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
    class ReliabilityContractAttribute: crate::System::Attribute {
        fields {
            pub _ConsistencyGuarantee_k__BackingField: crate::System::Runtime::ConstrainedExecution::Consistency,
            pub _Cer_k__BackingField: crate::System::Runtime::ConstrainedExecution::Cer,
        }
        methods {
            ctor fn New(consistencyGuarantee: crate::System::Runtime::ConstrainedExecution::Consistency, cer: crate::System::Runtime::ConstrainedExecution::Cer);
            inst fn _ctor(consistencyGuarantee: crate::System::Runtime::ConstrainedExecution::Consistency, cer: crate::System::Runtime::ConstrainedExecution::Cer) = ".ctor";
        }
    }
}
