use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+ResourceSet")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceSet", feature = "System+Resources+ResourceSet")]
    class ResourceSet: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub Reader: __il::Gc<crate::System::Resources::IResourceReader>,
            pub Table: __il::Gc<crate::System::Collections::Hashtable>,
            pub _caseInsensitiveTable: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            inst fn CommonInit();
            inst fn Dispose_1() = "Dispose";
            virtual(6) fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            inst fn GetCaseInsensitiveObjectInternal(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            inst fn GetEnumeratorHelper() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            inst fn GetObjectInternal(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            virtual(10) fn GetObject_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "GetObject";
            virtual(11) fn GetObject__cordl_bool1(name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<__il::Il2CppObject> = "GetObject";
            virtual(8) fn GetString_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetString";
            virtual(9) fn GetString__cordl_bool1(name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<__il::Il2CppString> = "GetString";
            ctor fn New_0();
            ctor fn New__cordl_bool1(junk: bool);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(junk: bool) = ".ctor";
        }
    }
}
