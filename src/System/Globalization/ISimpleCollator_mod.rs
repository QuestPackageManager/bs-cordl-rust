use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+ISimpleCollator")]
cordl_type! {
    #[il2cpp("System.Globalization", "ISimpleCollator", feature = "System+Globalization+ISimpleCollator")]
    interface ISimpleCollator, contract = ISimpleCollator_Methods {
        methods {
            virtual(1) fn Compare(s1: __il::Gc<__il::Il2CppString>, idx1: i32, len1: i32, s2: __il::Gc<__il::Il2CppString>, idx2: i32, len2: i32, options: crate::System::Globalization::CompareOptions) -> i32;
            virtual(0) fn GetSortKey(source: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> __il::Gc<crate::System::Globalization::SortKey>;
            virtual(4) fn IndexOf(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, opt: crate::System::Globalization::CompareOptions) -> i32;
            virtual(2) fn IsPrefix(src: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, opt: crate::System::Globalization::CompareOptions) -> bool;
            virtual(3) fn IsSuffix(src: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, opt: crate::System::Globalization::CompareOptions) -> bool;
            virtual(5) fn LastIndexOf(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, opt: crate::System::Globalization::CompareOptions) -> i32;
        }
    }
}
