use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+StringHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "StringHelpers", feature = "UnityEngine+InputSystem+Utilities+StringHelpers")]
    class StringHelpers: __il::Il2CppObject {
        methods {
            static fn CharacterSeparatedListsHaveAtLeastOneCommonElement(firstList: __il::Gc<__il::Il2CppString>, secondList: __il::Gc<__il::Il2CppString>, separator: __il::Il2CppChar) -> bool;
            static fn Contains_Il2CppChar0(str: __il::Gc<__il::Il2CppString>, ch: __il::Il2CppChar) -> bool = "Contains";
            static fn Contains_Il2CppString_StringComparison1(str: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>, comparison: crate::System::StringComparison) -> bool = "Contains";
            static fn CountOccurrences(str: __il::Gc<__il::Il2CppString>, ch: __il::Il2CppChar) -> i32;
            static fn Escape(str: __il::Gc<__il::Il2CppString>, chars: __il::Gc<__il::Il2CppString>, replacements: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ExpandTemplateString(_cordl_template: __il::Gc<__il::Il2CppString>, mapFunc: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            static fn FromNicifiedMemorySize(text: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<i64>, defaultMultiplier: i64) -> bool;
            static fn GetPlural(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn InvariantEqualsIgnoreCase(left: __il::Gc<__il::Il2CppString>, right: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsPrintable(ch: __il::Il2CppChar) -> bool;
            static fn Join_IEnumerable_1_Il2CppString1<TValue>(values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>, separator: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_Il2CppString_Il2CppArray0<TValue>(separator: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<TValue>>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn MakeUniqueName<TExisting>(baseName: __il::Gc<__il::Il2CppString>, existingSet: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TExisting>>, getNameFunc: __il::Gc<crate::System::Func_2<TExisting, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            static fn NicifyMemorySize(numBytes: i64) -> __il::Gc<__il::Il2CppString>;
            static fn ParseInt(str: __il::Gc<__il::Il2CppString>, pos: i32) -> i32;
            static fn ReadStringFromBuffer_ByRefMut1(buffer: crate::System::IntPtr, bufferSize: i32, offset: __il::ByRefMut<u32>) -> __il::Gc<__il::Il2CppString> = "ReadStringFromBuffer";
            static fn ReadStringFromBuffer_IntPtr_i32_0(buffer: crate::System::IntPtr, bufferSize: i32) -> __il::Gc<__il::Il2CppString> = "ReadStringFromBuffer";
            static fn Split(str: __il::Gc<__il::Il2CppString>, predicate: __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn Tokenize(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::Utilities::Substring>>;
            static fn Unescape(str: __il::Gc<__il::Il2CppString>, chars: __il::Gc<__il::Il2CppString>, replacements: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn WithAllWhitespaceStripped(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn WriteStringToBuffer_ByRefMut1(text: __il::Gc<__il::Il2CppString>, buffer: crate::System::IntPtr, bufferSizeInCharacters: i32, offset: __il::ByRefMut<u32>) -> bool = "WriteStringToBuffer";
            static fn WriteStringToBuffer_Il2CppString_IntPtr_i32_0(text: __il::Gc<__il::Il2CppString>, buffer: crate::System::IntPtr, bufferSizeInCharacters: i32) -> bool = "WriteStringToBuffer";
        }
    }
}
