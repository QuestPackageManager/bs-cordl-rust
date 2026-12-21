use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+SortKey")]
cordl_type! {
    #[il2cpp("System.Globalization", "SortKey", feature = "System+Globalization+SortKey")]
    class SortKey: __il::Il2CppObject {
        fields {
            pub source: __il::Gc<__il::Il2CppString>,
            pub key: __il::Gc<__il::Il2CppArray<u8>>,
            pub options: crate::System::Globalization::CompareOptions,
            pub lcid: i32,
        }
        methods {
            static fn Compare(sortkey1: __il::Gc<crate::System::Globalization::SortKey>, sortkey2: __il::Gc<crate::System::Globalization::SortKey>) -> i32;
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_3();
            ctor fn New_Il2CppString_Il2CppString_CompareOptions_Il2CppArray2(localeName: __il::Gc<__il::Il2CppString>, str: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions, keyData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_Il2CppString_CompareOptions0(lcid: i32, source: __il::Gc<__il::Il2CppString>, opt: crate::System::Globalization::CompareOptions);
            ctor fn New_i32_Il2CppString_Il2CppArray_CompareOptions_i32_i32_i32_i32_i32_i32_i32_i32_1(lcid: i32, source: __il::Gc<__il::Il2CppString>, buffer: __il::Gc<__il::Il2CppArray<u8>>, opt: crate::System::Globalization::CompareOptions, lv1Length: i32, lv2Length: i32, lv3Length: i32, kanaSmallLength: i32, markTypeLength: i32, katakanaLength: i32, kanaWidthLength: i32, identLength: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_3() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_CompareOptions_Il2CppArray2(localeName: __il::Gc<__il::Il2CppString>, str: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions, keyData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_Il2CppString_CompareOptions0(lcid: i32, source: __il::Gc<__il::Il2CppString>, opt: crate::System::Globalization::CompareOptions) = ".ctor";
            inst fn _ctor_i32_Il2CppString_Il2CppArray_CompareOptions_i32_i32_i32_i32_i32_i32_i32_i32_1(lcid: i32, source: __il::Gc<__il::Il2CppString>, buffer: __il::Gc<__il::Il2CppArray<u8>>, opt: crate::System::Globalization::CompareOptions, lv1Length: i32, lv2Length: i32, lv3Length: i32, kanaSmallLength: i32, markTypeLength: i32, katakanaLength: i32, kanaWidthLength: i32, identLength: i32) = ".ctor";
            virtual(5) fn get_KeyData() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn get_OriginalString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
