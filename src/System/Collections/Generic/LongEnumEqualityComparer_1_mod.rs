use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+LongEnumEqualityComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LongEnumEqualityComparer`1", feature = "System+Collections+Generic+LongEnumEqualityComparer_1")]
    class LongEnumEqualityComparer_1<T>: crate::System::Collections::Generic::EqualityComparer_1<T> {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(8) fn Equals_T_T0(x: T, y: T) -> bool = "Equals";
            virtual(2) fn GetHashCode_1() -> i32 = "GetHashCode";
            virtual(9) fn GetHashCode_T0(obj: T) -> i32 = "GetHashCode";
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(information: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(information: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
