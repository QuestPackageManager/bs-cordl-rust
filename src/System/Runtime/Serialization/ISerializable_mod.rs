use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ISerializable")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ISerializable", feature = "System+Runtime+Serialization+ISerializable")]
    interface ISerializable, contract = ISerializable_Methods {
        methods {
            virtual(0) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
        }
    }
}
