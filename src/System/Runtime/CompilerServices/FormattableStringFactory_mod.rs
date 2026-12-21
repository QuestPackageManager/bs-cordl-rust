use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+FormattableStringFactory")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "FormattableStringFactory", feature = "System+Runtime+CompilerServices+FormattableStringFactory")]
    class FormattableStringFactory: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+FormattableStringFactory+ConcreteFormattableString")]
            pub ConcreteFormattableString = crate::System::Runtime::CompilerServices::FormattableStringFactory_ConcreteFormattableString;
        }
        methods {
            static fn Create(format: __il::Gc<__il::Il2CppString>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::FormattableString>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+FormattableStringFactory+ConcreteFormattableString"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "FormattableStringFactory/ConcreteFormattableString", feature = "System+Runtime+CompilerServices+FormattableStringFactory+ConcreteFormattableString")]
    class FormattableStringFactory_ConcreteFormattableString: crate::System::FormattableString {
        fields {
            pub _format: __il::Gc<__il::Il2CppString>,
            pub _arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            virtual(8) fn GetArgument(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn GetArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New(format: __il::Gc<__il::Il2CppString>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            virtual(9) fn ToString(formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(format: __il::Gc<__il::Il2CppString>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            virtual(7) fn get_ArgumentCount() -> i32;
            virtual(5) fn get_Format() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
