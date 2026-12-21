use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebHeaderCollection")]
cordl_type! {
    #[il2cpp("System.Net", "WebHeaderCollection", feature = "System+Net+WebHeaderCollection")]
    class WebHeaderCollection: crate::System::Collections::Specialized::NameValueCollection {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_CommonHeaders: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_NumCommonHeaders: i32,
            pub m_InnerCollection: __il::Gc<crate::System::Collections::Specialized::NameValueCollection>,
            pub m_Type: crate::System::Net::WebHeaderCollectionType,
        }
        types {
            #[cfg(feature = "System+Net+WebHeaderCollection+RfcChar")]
            pub RfcChar = crate::System::Net::WebHeaderCollection_RfcChar;
        }
        methods {
            inst fn AddInternal(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            virtual(15) fn Add_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "Add";
            inst fn Add_Il2CppString1(header: __il::Gc<__il::Il2CppString>) = "Add";
            static fn AllowMultiValues(name: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn ChangeInternal(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            static fn CheckBadChars(name: __il::Gc<__il::Il2CppString>, isHeaderValue: bool) -> __il::Gc<__il::Il2CppString>;
            static fn ContainsNonAsciiChars(token: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GetAsString(cc: __il::Gc<crate::System::Collections::Specialized::NameValueCollection>, winInetCompat: bool, forTrace: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(22) fn GetKey(index: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            virtual(17) fn GetValues_Il2CppString0(header: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetValues";
            virtual(21) fn GetValues_i32_1(index: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetValues";
            virtual(16) fn Get_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Get";
            virtual(20) fn Get_i32_1(index: i32) -> __il::Gc<__il::Il2CppString> = "Get";
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_WebHeaderCollectionType1(_cordl_type: crate::System::Net::WebHeaderCollectionType);
            inst fn NormalizeCommonHeaders();
            virtual(12) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn RemoveInternal(name: __il::Gc<__il::Il2CppString>);
            inst fn Remove_HttpRequestHeader0(header: crate::System::Net::HttpRequestHeader) = "Remove";
            virtual(19) fn Remove_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = "Remove";
            virtual(18) fn Set(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn SetInternal(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn ThrowOnRestrictedHeader(headerName: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_WebHeaderCollectionType1(_cordl_type: crate::System::Net::WebHeaderCollectionType) = ".ctor";
            inst fn get_AllowHttpRequestHeader() -> bool;
            virtual(14) fn get_Count() -> i32;
            inst fn get_InnerCollection() -> __il::Gc<crate::System::Collections::Specialized::NameValueCollection>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+WebHeaderCollection+RfcChar")]
cordl_type! {
    #[il2cpp("System.Net", "WebHeaderCollection/RfcChar")]
    enum WebHeaderCollection_RfcChar: u8 {
        CR = 3u8,
        Colon = 6u8,
        Ctl = 2u8,
        Delim = 7u8,
        High = 0u8,
        LF = 4u8,
        Reg = 1u8,
        WS = 5u8,
    }
}
