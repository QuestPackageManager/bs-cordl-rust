use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+NameValueCollection")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "NameValueCollection", feature = "System+Collections+Specialized+NameValueCollection")]
    class NameValueCollection: crate::System::Collections::Specialized::NameObjectCollectionBase {
        fields {
            pub _all: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _allKeys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(15) fn Add(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            static fn GetAsOneString(list: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<__il::Il2CppString>;
            static fn GetAsStringArray(list: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(22) fn GetKey(index: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn GetValues_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetValues";
            virtual(21) fn GetValues_i32_1(index: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetValues";
            virtual(16) fn Get_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Get";
            virtual(20) fn Get_i32_1(index: i32) -> __il::Gc<__il::Il2CppString> = "Get";
            inst fn InvalidateCachedArrays();
            ctor fn New_0();
            ctor fn New_DBNull4(dummy: __il::Gc<crate::System::DBNull>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_1(capacity: i32);
            ctor fn New_i32_IEqualityComparer2(capacity: i32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>);
            virtual(19) fn Remove(name: __il::Gc<__il::Il2CppString>);
            virtual(18) fn Set(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_DBNull4(dummy: __il::Gc<crate::System::DBNull>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn _ctor_i32_IEqualityComparer2(capacity: i32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>) = ".ctor";
            inst fn get_Item(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn set_Item(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
        }
    }
}
