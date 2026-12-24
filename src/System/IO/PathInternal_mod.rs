use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+PathInternal")]
cordl_type! {
    #[il2cpp("System.IO", "PathInternal", feature = "System+IO+PathInternal")]
    class PathInternal: __il::Il2CppObject {
        methods {
            static fn EndsInDirectorySeparator(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn GetIsCaseSensitive() -> bool;
            static fn GetRootLength(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> i32;
            static fn IsDirectorySeparator(c: __il::Il2CppChar) -> bool;
            static fn IsPartiallyQualified(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsRoot(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn StartsWithDirectorySeparator(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn TrimEndingDirectorySeparator_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "TrimEndingDirectorySeparator";
            static fn TrimEndingDirectorySeparator_ReadOnlySpan_1_1(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar> = "TrimEndingDirectorySeparator";
            static fn get_IsCaseSensitive() -> bool;
        }
    }
}
