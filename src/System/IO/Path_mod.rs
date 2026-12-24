use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Path")]
cordl_type! {
    #[il2cpp("System.IO", "Path", feature = "System+IO+Path")]
    class Path: __il::Il2CppObject {
        methods {
            static fn CanonicalizePath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ChangeExtension(path: __il::Gc<__il::Il2CppString>, extension: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn CleanPath(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn Combine_Il2CppArray1(paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString> = "Combine";
            static fn Combine_Il2CppString_Il2CppString0(path1: __il::Gc<__il::Il2CppString>, path2: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Combine";
            static fn Combine_Il2CppString_Il2CppString_Il2CppString2(path1: __il::Gc<__il::Il2CppString>, path2: __il::Gc<__il::Il2CppString>, path3: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Combine";
            static fn Combine_Il2CppString_Il2CppString_Il2CppString_Il2CppString3(path1: __il::Gc<__il::Il2CppString>, path2: __il::Gc<__il::Il2CppString>, path3: __il::Gc<__il::Il2CppString>, path4: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Combine";
            static fn GetDirectoryName_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetDirectoryName";
            static fn GetDirectoryName_ReadOnlySpan_1_1(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar> = "GetDirectoryName";
            static fn GetExtension(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetFileNameWithoutExtension(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetFileName_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetFileName";
            static fn GetFileName_ReadOnlySpan_1_1(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar> = "GetFileName";
            static fn GetFullPath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetFullPathInternal(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetInvalidPathChars() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn GetPathRoot(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetTempFileName() -> __il::Gc<__il::Il2CppString>;
            static fn GetTempPath() -> __il::Gc<__il::Il2CppString>;
            static fn InsecureGetFullPath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn IsDirectorySeparator(c: __il::Il2CppChar) -> bool;
            static fn IsPathRooted_Il2CppString1(path: __il::Gc<__il::Il2CppString>) -> bool = "IsPathRooted";
            static fn IsPathRooted_ReadOnlySpan_1_0(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool = "IsPathRooted";
            static fn JoinInternal_ReadOnlySpan_1_1(first: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, second: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, third: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<__il::Il2CppString> = "JoinInternal";
            static fn JoinInternal_ReadOnlySpan_1_ReadOnlySpan_1_0(first: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, second: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<__il::Il2CppString> = "JoinInternal";
            static fn Join_ReadOnlySpan_1_1(path1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, path2: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, path3: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_ReadOnlySpan_1_ReadOnlySpan_1_0(path1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, path2: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn TryJoin(path1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, path2: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn findExtension(path: __il::Gc<__il::Il2CppString>) -> i32;
            static fn get_temp_path() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
