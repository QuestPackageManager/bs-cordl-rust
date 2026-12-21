use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+RuntimeResourceSet")]
cordl_type! {
    #[il2cpp("System.Resources", "RuntimeResourceSet", feature = "System+Resources+RuntimeResourceSet")]
    class RuntimeResourceSet: crate::System::Resources::ResourceSet {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _resCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::System::Resources::ResourceLocator>>,
            pub _defaultReader: __il::Gc<crate::System::Resources::ResourceReader>,
            pub _caseInsensitiveTable: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::System::Resources::ResourceLocator>>,
            pub _haveReadFromReader: bool,
        }
        consts {
            Version: i32 = 2i32;
        }
        methods {
            virtual(6) fn Dispose(disposing: bool);
            virtual(7) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            inst fn GetEnumeratorHelper() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            virtual(10) fn GetObject_Il2CppString0(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "GetObject";
            virtual(11) fn GetObject__cordl_bool1(key: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<__il::Il2CppObject> = "GetObject";
            inst fn GetObject__cordl_bool__cordl_bool2(key: __il::Gc<__il::Il2CppString>, ignoreCase: bool, isString: bool) -> __il::Gc<__il::Il2CppObject> = "GetObject";
            virtual(8) fn GetString_Il2CppString0(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetString";
            virtual(9) fn GetString__cordl_bool1(key: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<__il::Il2CppString> = "GetString";
            ctor fn New_Il2CppString0(fileName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Stream1(stream: __il::Gc<crate::System::IO::Stream>);
            inst fn ResolveResourceLocator(resLocation: crate::System::Resources::ResourceLocator, key: __il::Gc<__il::Il2CppString>, copyOfCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::System::Resources::ResourceLocator>>, keyInWrongCase: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_Il2CppString0(fileName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Stream1(stream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
