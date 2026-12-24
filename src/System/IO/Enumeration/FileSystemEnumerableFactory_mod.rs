use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerableFactory")]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemEnumerableFactory", feature = "System+IO+Enumeration+FileSystemEnumerableFactory")]
    class FileSystemEnumerableFactory: __il::Il2CppObject {
        methods {
            static fn MatchesPattern(expression: __il::Gc<__il::Il2CppString>, name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: __il::Gc<crate::System::IO::EnumerationOptions>) -> bool;
            static fn NormalizeInputs(directory: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, expression: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, options: __il::Gc<crate::System::IO::EnumerationOptions>);
            static fn UserDirectories(directory: __il::Gc<__il::Il2CppString>, expression: __il::Gc<__il::Il2CppString>, options: __il::Gc<crate::System::IO::EnumerationOptions>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn UserEntries(directory: __il::Gc<__il::Il2CppString>, expression: __il::Gc<__il::Il2CppString>, options: __il::Gc<crate::System::IO::EnumerationOptions>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn UserFiles(directory: __il::Gc<__il::Il2CppString>, expression: __il::Gc<__il::Il2CppString>, options: __il::Gc<crate::System::IO::EnumerationOptions>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
