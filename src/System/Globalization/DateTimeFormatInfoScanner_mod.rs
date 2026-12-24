use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+DateTimeFormatInfoScanner")]
cordl_type! {
    #[il2cpp("System.Globalization", "DateTimeFormatInfoScanner", feature = "System+Globalization+DateTimeFormatInfoScanner")]
    class DateTimeFormatInfoScanner: __il::Il2CppObject {
        fields {
            pub m_dateWords: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _ymdFlags: crate::System::Globalization::DateTimeFormatInfoScanner_FoundDatePattern,
        }
        types {
            #[cfg(feature = "System+Globalization+DateTimeFormatInfoScanner+FoundDatePattern")]
            pub FoundDatePattern = crate::System::Globalization::DateTimeFormatInfoScanner_FoundDatePattern;
        }
        methods {
            inst fn AddDateWordOrPostfix(formatPostfix: __il::Gc<__il::Il2CppString>, str: __il::Gc<__il::Il2CppString>);
            inst fn AddDateWords(pattern: __il::Gc<__il::Il2CppString>, index: i32, formatPostfix: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn AddIgnorableSymbols(text: __il::Gc<__il::Il2CppString>);
            static fn ArrayElementsBeginWithDigit(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> bool;
            static fn ArrayElementsHaveSpace(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> bool;
            static fn EqualStringArrays(array1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, array2: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> bool;
            inst fn GetDateWordsOfDTFI(dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetFormatFlagGenitiveMonth(monthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, genitveMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, abbrevMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, genetiveAbbrevMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> crate::System::Globalization::FORMATFLAGS;
            static fn GetFormatFlagUseHebrewCalendar(calID: i32) -> crate::System::Globalization::FORMATFLAGS;
            static fn GetFormatFlagUseSpaceInDayNames(dayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, abbrevDayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> crate::System::Globalization::FORMATFLAGS;
            static fn GetFormatFlagUseSpaceInMonthNames(monthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, genitveMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, abbrevMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, genetiveAbbrevMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> crate::System::Globalization::FORMATFLAGS;
            ctor fn New();
            inst fn ScanDateWord(pattern: __il::Gc<__il::Il2CppString>);
            static fn ScanRepeatChar(pattern: __il::Gc<__il::Il2CppString>, ch: __il::Il2CppChar, index: i32, count: __il::ByRefMut<i32>) -> i32;
            static fn SkipWhiteSpacesAndNonLetter(pattern: __il::Gc<__il::Il2CppString>, currentIndex: i32) -> i32;
            inst fn _ctor() = ".ctor";
            static fn get_KnownWords() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+DateTimeFormatInfoScanner+FoundDatePattern")]
cordl_type! {
    #[il2cpp("System.Globalization", "DateTimeFormatInfoScanner/FoundDatePattern")]
    enum DateTimeFormatInfoScanner_FoundDatePattern: i32 {
        FoundDayPatternFlag = 4i32,
        FoundMonthPatternFlag = 2i32,
        FoundYMDPatternFlag = 7i32,
        FoundYearPatternFlag = 1i32,
        None = 0i32,
    }
}
