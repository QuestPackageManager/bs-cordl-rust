use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+MultipartContent")]
cordl_type! {
    #[il2cpp("System.Net.Http", "MultipartContent", feature = "System+Net+Http+MultipartContent")]
    class MultipartContent: crate::System::Net::Http::HttpContent {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Net::Http::HttpContent>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub nested_content: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::HttpContent>>>,
            pub boundary: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(11) fn Add(content: __il::Gc<crate::System::Net::Http::HttpContent>);
            virtual(6) fn Dispose(disposing: bool);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Net::Http::HttpContent>>>;
            static fn IsValidRFC2049(s: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_Il2CppString0(subtype: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString1(subtype: __il::Gc<__il::Il2CppString>, boundary: __il::Gc<__il::Il2CppString>);
            virtual(7) fn SerializeToStreamAsync(stream: __il::Gc<crate::System::IO::Stream>, context: __il::Gc<crate::System::Net::TransportContext>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            virtual(8) fn TryComputeLength(length: __il::ByRefMut<i64>) -> bool;
            inst fn _ctor_Il2CppString0(subtype: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString1(subtype: __il::Gc<__il::Il2CppString>, boundary: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
