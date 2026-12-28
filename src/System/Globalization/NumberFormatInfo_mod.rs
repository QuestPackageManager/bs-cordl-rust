use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+NumberFormatInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "NumberFormatInfo", feature = "System+Globalization+NumberFormatInfo")]
    class NumberFormatInfo: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::IFormatProvider,
        }
        fields {
            pub numberGroupSizes: __il::Gc<__il::Il2CppArray<i32>>,
            pub currencyGroupSizes: __il::Gc<__il::Il2CppArray<i32>>,
            pub percentGroupSizes: __il::Gc<__il::Il2CppArray<i32>>,
            pub positiveSign: __il::Gc<__il::Il2CppString>,
            pub negativeSign: __il::Gc<__il::Il2CppString>,
            pub numberDecimalSeparator: __il::Gc<__il::Il2CppString>,
            pub numberGroupSeparator: __il::Gc<__il::Il2CppString>,
            pub currencyGroupSeparator: __il::Gc<__il::Il2CppString>,
            pub currencyDecimalSeparator: __il::Gc<__il::Il2CppString>,
            pub currencySymbol: __il::Gc<__il::Il2CppString>,
            pub ansiCurrencySymbol: __il::Gc<__il::Il2CppString>,
            pub nanSymbol: __il::Gc<__il::Il2CppString>,
            pub positiveInfinitySymbol: __il::Gc<__il::Il2CppString>,
            pub negativeInfinitySymbol: __il::Gc<__il::Il2CppString>,
            pub percentDecimalSeparator: __il::Gc<__il::Il2CppString>,
            pub percentGroupSeparator: __il::Gc<__il::Il2CppString>,
            pub percentSymbol: __il::Gc<__il::Il2CppString>,
            pub perMilleSymbol: __il::Gc<__il::Il2CppString>,
            pub nativeDigits: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_dataItem: i32,
            pub numberDecimalDigits: i32,
            pub currencyDecimalDigits: i32,
            pub currencyPositivePattern: i32,
            pub currencyNegativePattern: i32,
            pub numberNegativePattern: i32,
            pub percentPositivePattern: i32,
            pub percentNegativePattern: i32,
            pub percentDecimalDigits: i32,
            pub digitSubstitution: i32,
            pub isReadOnly: bool,
            pub m_useUserOverride: bool,
            pub m_isInvariant: bool,
            pub validForParseAsNumber: bool,
            pub validForParseAsCurrency: bool,
        }
        consts {
            InvalidNumberStyles: i32 = -1024i32;
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetFormat(formatType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetInstance(formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<crate::System::Globalization::NumberFormatInfo>;
            ctor fn New_0();
            ctor fn New_CultureData1(cultureData: __il::Gc<crate::System::Globalization::CultureData>);
            inst fn OnDeserialized(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnSerializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            static fn ReadOnly(nfi: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<crate::System::Globalization::NumberFormatInfo>;
            static fn ValidateParseStyleFloatingPoint(style: crate::System::Globalization::NumberStyles);
            static fn ValidateParseStyleInteger(style: crate::System::Globalization::NumberStyles);
            static fn VerifyGroupSeparator(groupSep: __il::Gc<__il::Il2CppString>, propertyName: __il::Gc<__il::Il2CppString>);
            inst fn VerifyWritable();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CultureData1(cultureData: __il::Gc<crate::System::Globalization::CultureData>) = ".ctor";
            inst fn get_CurrencyDecimalDigits() -> i32;
            inst fn get_CurrencyDecimalSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CurrencyGroupSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CurrencyGroupSizes() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_CurrencyNegativePattern() -> i32;
            inst fn get_CurrencyPositivePattern() -> i32;
            inst fn get_CurrencySymbol() -> __il::Gc<__il::Il2CppString>;
            static fn get_CurrentInfo() -> __il::Gc<crate::System::Globalization::NumberFormatInfo>;
            static fn get_InvariantInfo() -> __il::Gc<crate::System::Globalization::NumberFormatInfo>;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_NaNSymbol() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NegativeInfinitySymbol() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NegativeSign() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NumberDecimalDigits() -> i32;
            inst fn get_NumberDecimalSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NumberGroupSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NumberGroupSizes() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_NumberNegativePattern() -> i32;
            inst fn get_PerMilleSymbol() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PercentDecimalDigits() -> i32;
            inst fn get_PercentDecimalSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PercentGroupSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PercentGroupSizes() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_PercentNegativePattern() -> i32;
            inst fn get_PercentPositivePattern() -> i32;
            inst fn get_PercentSymbol() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PositiveInfinitySymbol() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PositiveSign() -> __il::Gc<__il::Il2CppString>;
            inst fn set_NaNSymbol(value: __il::Gc<__il::Il2CppString>);
            inst fn set_NumberGroupSeparator(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
