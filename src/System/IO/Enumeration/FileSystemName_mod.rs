use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemName")]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemName", feature = "System+IO+Enumeration+FileSystemName")]
    class FileSystemName: __il::Il2CppObject {
        methods {
            static fn MatchPattern(expression: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, ignoreCase: bool, useExtendedWildcards: bool) -> bool;
            static fn MatchesSimpleExpression(expression: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, ignoreCase: bool) -> bool;
            static fn MatchesWin32Expression(expression: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, ignoreCase: bool) -> bool;
            static fn TranslateWin32Expression(expression: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
