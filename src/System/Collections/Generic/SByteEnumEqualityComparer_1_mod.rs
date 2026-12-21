use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+SByteEnumEqualityComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SByteEnumEqualityComparer`1", feature = "System+Collections+Generic+SByteEnumEqualityComparer_1")]
    class SByteEnumEqualityComparer_1<T>: crate::System::Collections::Generic::EnumEqualityComparer_1<T> {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            virtual(9) fn GetHashCode(obj: T) -> i32;
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(information: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(information: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
