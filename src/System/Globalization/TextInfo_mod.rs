use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+TextInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "TextInfo", feature = "System+Globalization+TextInfo")]
    class TextInfo: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
        }
        fields {
            pub m_isReadOnly: bool,
            pub m_cultureName: __il::Gc<__il::Il2CppString>,
            pub m_cultureData: __il::Gc<crate::System::Globalization::CultureData>,
            pub m_textInfoName: __il::Gc<__il::Il2CppString>,
            pub m_IsAsciiCasingSameAsInvariant: crate::System::Nullable_1<bool>,
            pub customCultureName: __il::Gc<__il::Il2CppString>,
            pub m_useUserOverride: bool,
            pub m_win32LangID: i32,
        }
        methods {
            static fn AddNonLetter(result: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, input: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, inputIndex: i32, charLen: i32) -> i32;
            inst fn AddTitlecaseLetter(result: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, input: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, inputIndex: i32, charLen: i32) -> i32;
            inst fn ChangeCase(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, destination: crate::System::Span_1<__il::Il2CppChar>, toUpper: bool);
            virtual(6) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn IsAscii(c: __il::Il2CppChar) -> bool;
            static fn IsLetterCategory(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn IsWordSeparator(category: crate::System::Globalization::UnicodeCategory) -> bool;
            ctor fn New_1();
            ctor fn New_CultureData0(cultureData: __il::Gc<crate::System::Globalization::CultureData>);
            inst fn OnDeserialized_0() = "OnDeserialized";
            inst fn OnDeserialized_StreamingContext1(ctx: crate::System::Runtime::Serialization::StreamingContext) = "OnDeserialized";
            inst fn OnDeserializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnSerializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetReadOnlyState(readOnly: bool);
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            static fn ToLowerAsciiInvariant(c: __il::Il2CppChar) -> __il::Il2CppChar;
            inst fn ToLowerInternal_Il2CppChar1(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToLowerInternal";
            inst fn ToLowerInternal_Il2CppString0(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToLowerInternal";
            virtual(7) fn ToLower_Il2CppChar0(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToLower";
            virtual(8) fn ToLower_Il2CppString1(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToLower";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn ToTitleCase(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ToUpperAsciiInvariant_Il2CppChar0(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToUpperAsciiInvariant";
            inst fn ToUpperAsciiInvariant_ReadOnlySpan_1_Span_1_1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, destination: crate::System::Span_1<__il::Il2CppChar>) = "ToUpperAsciiInvariant";
            inst fn ToUpperInternal_Il2CppChar1(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToUpperInternal";
            inst fn ToUpperInternal_Il2CppString0(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToUpperInternal";
            virtual(9) fn ToUpper_Il2CppChar0(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToUpper";
            virtual(10) fn ToUpper_Il2CppString1(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToUpper";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_CultureData0(cultureData: __il::Gc<crate::System::Globalization::CultureData>) = ".ctor";
            inst fn get_CultureName() -> __il::Gc<__il::Il2CppString>;
            static fn get_Invariant() -> __il::Gc<crate::System::Globalization::TextInfo>;
            inst fn get_IsAsciiCasingSameAsInvariant() -> bool;
        }
    }
}
