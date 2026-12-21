use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+ByteArrayContent")]
cordl_type! {
    #[il2cpp("System.Net.Http", "ByteArrayContent", feature = "System+Net+Http+ByteArrayContent")]
    class ByteArrayContent: crate::System::Net::Http::HttpContent {
        fields {
            pub content: __il::Gc<__il::Il2CppArray<u8>>,
            pub offset: i32,
            pub count: i32,
        }
        methods {
            virtual(5) fn CreateContentReadStreamAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            ctor fn New(content: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(7) fn SerializeToStreamAsync(stream: __il::Gc<crate::System::IO::Stream>, context: __il::Gc<crate::System::Net::TransportContext>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(8) fn TryComputeLength(length: __il::ByRefMut<i64>) -> bool;
            inst fn _ctor(content: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
