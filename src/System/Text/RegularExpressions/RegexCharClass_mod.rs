use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexCharClass")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexCharClass", feature = "System+Text+RegularExpressions+RegexCharClass")]
    class RegexCharClass: __il::Il2CppObject {
        fields {
            pub _rangelist: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Text::RegularExpressions::RegexCharClass_SingleRange>>,
            pub _categories: __il::Gc<crate::System::Text::StringBuilder>,
            pub _canonical: bool,
            pub _negate: bool,
            pub _subtractor: __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>,
        }
        types {
            #[cfg(feature = "System+Text+RegularExpressions+RegexCharClass+LowerCaseMapping")]
            pub LowerCaseMapping = crate::System::Text::RegularExpressions::RegexCharClass_LowerCaseMapping;
            #[cfg(feature = "System+Text+RegularExpressions+RegexCharClass+SingleRange")]
            pub SingleRange = crate::System::Text::RegularExpressions::RegexCharClass_SingleRange;
            #[cfg(feature = "System+Text+RegularExpressions+RegexCharClass+SingleRangeComparer")]
            pub SingleRangeComparer = crate::System::Text::RegularExpressions::RegexCharClass_SingleRangeComparer;
        }
        methods {
            inst fn AddCategory(category: __il::Gc<__il::Il2CppString>);
            inst fn AddCategoryFromName(categoryName: __il::Gc<__il::Il2CppString>, invert: bool, caseInsensitive: bool, pattern: __il::Gc<__il::Il2CppString>);
            inst fn AddChar(c: __il::Il2CppChar);
            inst fn AddCharClass(cc: __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>);
            inst fn AddDigit(ecma: bool, negate: bool, pattern: __il::Gc<__il::Il2CppString>);
            inst fn AddLowercase(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn AddLowercaseRange(chMin: __il::Il2CppChar, chMax: __il::Il2CppChar, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn AddRange(first: __il::Il2CppChar, last: __il::Il2CppChar);
            inst fn AddSet(set: __il::Gc<__il::Il2CppString>);
            inst fn AddSpace(ecma: bool, negate: bool);
            inst fn AddSubtraction(sub: __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>);
            inst fn AddWord(ecma: bool, negate: bool);
            inst fn Canonicalize();
            static fn CharInCategory(ch: __il::Il2CppChar, set: __il::Gc<__il::Il2CppString>, start: i32, mySetLength: i32, myCategoryLength: i32) -> bool;
            static fn CharInCategoryGroup(ch: __il::Il2CppChar, chcategory: crate::System::Globalization::UnicodeCategory, category: __il::Gc<__il::Il2CppString>, i: __il::ByRefMut<i32>) -> bool;
            static fn CharInClass(ch: __il::Il2CppChar, set: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CharInClassInternal(ch: __il::Il2CppChar, set: __il::Gc<__il::Il2CppString>, start: i32, mySetLength: i32, myCategoryLength: i32) -> bool;
            static fn CharInClassRecursive(ch: __il::Il2CppChar, set: __il::Gc<__il::Il2CppString>, start: i32) -> bool;
            inst fn GetRangeAt(i: i32) -> crate::System::Text::RegularExpressions::RegexCharClass_SingleRange;
            static fn IsECMAWordChar(ch: __il::Il2CppChar) -> bool;
            static fn IsEmpty(charClass: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsMergeable(charClass: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsNegated(set: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsSingleton(set: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsSingletonInverse(set: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsSubtraction(charClass: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsWordChar(ch: __il::Il2CppChar) -> bool;
            static fn NegateCategory(category: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New__cordl_bool_List_1_StringBuilder_RegexCharClass1(negate: bool, ranges: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Text::RegularExpressions::RegexCharClass_SingleRange>>, categories: __il::Gc<crate::System::Text::StringBuilder>, subtraction: __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>);
            static fn Parse(charClass: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>;
            static fn ParseRecursive(charClass: __il::Gc<__il::Il2CppString>, start: i32) -> __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>;
            inst fn RangeCount() -> i32;
            static fn SetFromProperty(capname: __il::Gc<__il::Il2CppString>, invert: bool, pattern: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SingletonChar(set: __il::Gc<__il::Il2CppString>) -> __il::Il2CppChar;
            inst fn ToStringClass() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool_List_1_StringBuilder_RegexCharClass1(negate: bool, ranges: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Text::RegularExpressions::RegexCharClass_SingleRange>>, categories: __il::Gc<crate::System::Text::StringBuilder>, subtraction: __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>) = ".ctor";
            inst fn get_CanMerge() -> bool;
            inst fn set_Negate(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexCharClass+LowerCaseMapping")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexCharClass/LowerCaseMapping", feature = "System+Text+RegularExpressions+RegexCharClass+LowerCaseMapping")]
    struct RegexCharClass_LowerCaseMapping {
        fields {
            pub ChMin: __il::Il2CppChar,
            pub ChMax: __il::Il2CppChar,
            pub LcOp: i32,
            pub Data: i32,
        }
        methods {
            inst fn _ctor(chMin: __il::Il2CppChar, chMax: __il::Il2CppChar, lcOp: i32, data: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexCharClass+SingleRange")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexCharClass/SingleRange", feature = "System+Text+RegularExpressions+RegexCharClass+SingleRange")]
    struct RegexCharClass_SingleRange {
        fields {
            pub First: __il::Il2CppChar,
            pub Last: __il::Il2CppChar,
        }
        methods {
            inst fn _ctor(first: __il::Il2CppChar, last: __il::Il2CppChar) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexCharClass+SingleRangeComparer")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexCharClass/SingleRangeComparer", feature = "System+Text+RegularExpressions+RegexCharClass+SingleRangeComparer")]
    class RegexCharClass_SingleRangeComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::System::Text::RegularExpressions::RegexCharClass_SingleRange>,
        }
        methods {
            inst fn Compare(x: crate::System::Text::RegularExpressions::RegexCharClass_SingleRange, y: crate::System::Text::RegularExpressions::RegexCharClass_SingleRange) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
