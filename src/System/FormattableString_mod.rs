use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+FormattableString")]
cordl_type! {
    #[il2cpp("System", "FormattableString", feature = "System+FormattableString")]
    class FormattableString: __il::Il2CppObject, contract = FormattableString_Methods {
        implements {
            crate::System::IFormattable,
        }
        methods {
            abstract(8) fn GetArgument(index: i32) -> __il::Gc<__il::Il2CppObject>;
            abstract(6) fn GetArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New();
            inst fn System_IFormattable_ToString(ignored: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "System.IFormattable.ToString";
            virtual(3) fn ToString_1() -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(9) fn ToString_IFormatProvider0(formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor() = ".ctor";
            abstract(7) fn get_ArgumentCount() -> i32;
            abstract(5) fn get_Format() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
