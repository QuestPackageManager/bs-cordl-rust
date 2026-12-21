use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+LowLevel+Unsafe+JobProducerTypeAttribute")]
cordl_type! {
    #[il2cpp("Unity.Jobs.LowLevel.Unsafe", "JobProducerTypeAttribute", feature = "Unity+Jobs+LowLevel+Unsafe+JobProducerTypeAttribute")]
    class JobProducerTypeAttribute: crate::System::Attribute {
        fields {
            pub _ProducerType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(producerType: __il::Gc<crate::System::Type>);
            inst fn _ctor(producerType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
