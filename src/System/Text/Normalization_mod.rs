use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+Normalization")]
cordl_type! {
    #[il2cpp("System.Text", "Normalization", feature = "System+Text+Normalization")]
    class Normalization: __il::Il2CppObject {
        methods {
            static fn CharMapIdx(cp: i32) -> i32;
            static fn CombineHangul(sb: __il::Gc<crate::System::Text::StringBuilder>, s: __il::Gc<__il::Il2CppString>, current: i32) -> i32;
            static fn Combine_Il2CppString0(source: __il::Gc<__il::Il2CppString>, start: i32, checkType: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Combine";
            static fn Combine_StringBuilder1(sb: __il::Gc<crate::System::Text::StringBuilder>, i: i32, checkType: i32) = "Combine";
            static fn Compose(source: __il::Gc<__il::Il2CppString>, checkType: i32) -> __il::Gc<__il::Il2CppString>;
            static fn DecomposeChar(sb: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, buf: __il::ByRefMut<__il::Gc<__il::Il2CppArray<i32>>>, s: __il::Gc<__il::Il2CppString>, i: i32, checkType: i32, start: __il::ByRefMut<i32>);
            static fn Decompose_ByRefMut_i32_1(source: __il::Gc<__il::Il2CppString>, sb: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, checkType: i32) = "Decompose";
            static fn Decompose_i32_0(source: __il::Gc<__il::Il2CppString>, checkType: i32) -> __il::Gc<__il::Il2CppString> = "Decompose";
            static fn Fetch(sb: __il::Gc<crate::System::Text::StringBuilder>, s: __il::Gc<__il::Il2CppString>, i: i32) -> i32;
            static fn GetCanonical(c: i32, buf: __il::Gc<__il::Il2CppArray<i32>>, bufIdx: i32, checkType: i32) -> i32;
            static fn GetCanonicalHangul(s: i32, buf: __il::Gc<__il::Il2CppArray<i32>>, bufIdx: i32) -> i32;
            static fn GetCombiningClass(c: i32) -> u8;
            static fn GetPrimaryCompositeFromMapIndex(src: i32) -> i32;
            static fn GetPrimaryCompositeHelperIndex(cp: i32) -> i32;
            static fn Normalize_NormalizationForm0(source: __il::Gc<__il::Il2CppString>, normalizationForm: crate::System::Text::NormalizationForm) -> __il::Gc<__il::Il2CppString> = "Normalize";
            static fn Normalize_i32_1(source: __il::Gc<__il::Il2CppString>, _cordl_type: i32) -> __il::Gc<__il::Il2CppString> = "Normalize";
            static fn PropValue(cp: i32) -> u32;
            static fn QuickCheck(c: __il::Il2CppChar, _cordl_type: i32) -> crate::System::Text::NormalizationCheck;
            static fn ReorderCanonical(src: __il::Gc<__il::Il2CppString>, sb: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, start: i32);
            static fn TryCompose(i: i32, starter: i32, candidate: i32) -> i32;
            static fn TryComposeWithPreviousStarter(sb: __il::Gc<crate::System::Text::StringBuilder>, s: __il::Gc<__il::Il2CppString>, current: i32) -> i32;
            static fn load_normalization_resource(props: __il::ByRefMut<crate::System::IntPtr>, mappedChars: __il::ByRefMut<crate::System::IntPtr>, charMapIndex: __il::ByRefMut<crate::System::IntPtr>, helperIndex: __il::ByRefMut<crate::System::IntPtr>, mapIdxToComposite: __il::ByRefMut<crate::System::IntPtr>, combiningClass: __il::ByRefMut<crate::System::IntPtr>);
        }
    }
}
