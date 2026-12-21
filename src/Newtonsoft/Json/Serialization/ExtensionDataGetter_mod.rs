use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ExtensionDataGetter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ExtensionDataGetter", feature = "Newtonsoft+Json+Serialization+ExtensionDataGetter")]
    class ExtensionDataGetter: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(o: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>>;
            virtual(13) fn Invoke(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
