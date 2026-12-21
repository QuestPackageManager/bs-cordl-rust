use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlCharType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCharType", feature = "System+Xml+XmlCharType")]
    struct XmlCharType {
        fields {
            pub charProperties: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn CombineSurrogateChar(lowChar: i32, highChar: i32) -> i32;
            static fn InRange(value: i32, start: i32, end: i32) -> bool;
            static fn InitInstance();
            inst fn IsCharData(ch: char) -> bool;
            static fn IsDigit(ch: char) -> bool;
            static fn IsHighSurrogate(ch: i32) -> bool;
            inst fn IsLetter(ch: char) -> bool;
            static fn IsLowSurrogate(ch: i32) -> bool;
            inst fn IsNCNameCharXml4e(ch: char) -> bool;
            inst fn IsNCNameSingleChar(ch: char) -> bool;
            inst fn IsNameCharXml4e(ch: char) -> bool;
            inst fn IsNameSingleChar(ch: char) -> bool;
            inst fn IsOnlyCharData(str: __il::Gc<__il::Il2CppString>) -> i32;
            static fn IsOnlyDigits(str: __il::Gc<__il::Il2CppString>, startPos: i32, len: i32) -> bool;
            inst fn IsOnlyWhitespace(str: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsOnlyWhitespaceWithPos(str: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IsPubidChar(ch: char) -> bool;
            inst fn IsPublicId(str: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IsStartNCNameCharXml4e(ch: char) -> bool;
            inst fn IsStartNCNameSingleChar(ch: char) -> bool;
            static fn IsSurrogate(ch: i32) -> bool;
            inst fn IsTextChar(ch: char) -> bool;
            inst fn IsWhiteSpace(ch: char) -> bool;
            static fn SetProperties(chProps: __il::Gc<__il::Il2CppArray<u8>>, ranges: __il::Gc<__il::Il2CppString>, value: u8);
            static fn SplitSurrogateChar(combinedChar: i32, lowChar: __il::ByRefMut<char>, highChar: __il::ByRefMut<char>);
            inst fn _ctor(charProperties: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            static fn get_Instance() -> crate::System::Xml::XmlCharType;
            static fn get_StaticLock() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
