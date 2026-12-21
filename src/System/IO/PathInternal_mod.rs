use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+PathInternal")]
cordl_type! {
    #[il2cpp("System.IO", "PathInternal", feature = "System+IO+PathInternal")]
    class PathInternal: __il::Il2CppObject {
        methods {
            static fn EndsInDirectorySeparator(path: crate::System::ReadOnlySpan_1<char>) -> bool;
            static fn GetIsCaseSensitive() -> bool;
            static fn GetRootLength(path: crate::System::ReadOnlySpan_1<char>) -> i32;
            static fn IsDirectorySeparator(c: char) -> bool;
            static fn IsPartiallyQualified(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsRoot(path: crate::System::ReadOnlySpan_1<char>) -> bool;
            static fn StartsWithDirectorySeparator(path: crate::System::ReadOnlySpan_1<char>) -> bool;
            static fn TrimEndingDirectorySeparator_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "TrimEndingDirectorySeparator";
            static fn TrimEndingDirectorySeparator_ReadOnlySpan_1_1(path: crate::System::ReadOnlySpan_1<char>) -> crate::System::ReadOnlySpan_1<char> = "TrimEndingDirectorySeparator";
            static fn get_IsCaseSensitive() -> bool;
        }
    }
}
