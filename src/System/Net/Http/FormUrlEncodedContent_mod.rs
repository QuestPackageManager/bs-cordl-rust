use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+FormUrlEncodedContent")]
cordl_type! {
    #[il2cpp("System.Net.Http", "FormUrlEncodedContent", feature = "System+Net+Http+FormUrlEncodedContent")]
    class FormUrlEncodedContent: crate::System::Net::Http::ByteArrayContent {
        methods {
            static fn EncodeContent(nameValueCollection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(nameValueCollection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>>);
            static fn SerializeValue(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(nameValueCollection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>>) = ".ctor";
        }
    }
}
