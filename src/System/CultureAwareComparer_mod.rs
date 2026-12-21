use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+CultureAwareComparer")]
cordl_type! {
    #[il2cpp("System", "CultureAwareComparer", feature = "System+CultureAwareComparer")]
    class CultureAwareComparer: crate::System::StringComparer {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>,
            pub _options: crate::System::Globalization::CompareOptions,
        }
        methods {
            virtual(10) fn Compare(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(11) fn Equals_Il2CppString_Il2CppString0(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            virtual(2) fn GetHashCode_1() -> i32 = "GetHashCode";
            virtual(12) fn GetHashCode_Il2CppString0(obj: __il::Gc<__il::Il2CppString>) -> i32 = "GetHashCode";
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_CompareInfo_CompareOptions1(compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>, options: crate::System::Globalization::CompareOptions);
            ctor fn New_CultureInfo_CompareOptions0(culture: __il::Gc<crate::System::Globalization::CultureInfo>, options: crate::System::Globalization::CompareOptions);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_CompareInfo_CompareOptions1(compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>, options: crate::System::Globalization::CompareOptions) = ".ctor";
            inst fn _ctor_CultureInfo_CompareOptions0(culture: __il::Gc<crate::System::Globalization::CultureInfo>, options: crate::System::Globalization::CompareOptions) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
