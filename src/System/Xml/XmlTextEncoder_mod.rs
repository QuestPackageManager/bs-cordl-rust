use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlTextEncoder")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextEncoder", feature = "System+Xml+XmlTextEncoder")]
    class XmlTextEncoder: __il::Il2CppObject {
        fields {
            pub textWriter: __il::Gc<crate::System::IO::TextWriter>,
            pub inAttribute: bool,
            pub quoteChar: u16,
            pub attrValue: __il::Gc<crate::System::Text::StringBuilder>,
            pub cacheAttrValue: bool,
            pub xmlCharType: crate::System::Xml::XmlCharType,
        }
        methods {
            inst fn EndAttribute();
            ctor fn New(textWriter: __il::Gc<crate::System::IO::TextWriter>);
            inst fn StartAttribute(cacheAttrValue: bool);
            inst fn WriteCharEntity(ch: char);
            inst fn WriteCharEntityImpl_Il2CppString1(strVal: __il::Gc<__il::Il2CppString>) = "WriteCharEntityImpl";
            inst fn WriteCharEntityImpl__cordl_char0(ch: char) = "WriteCharEntityImpl";
            inst fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            inst fn WriteEntityRefImpl(name: __il::Gc<__il::Il2CppString>);
            inst fn WriteRaw(array: __il::Gc<__il::Il2CppArray<char>>, offset: i32, count: i32);
            inst fn WriteRawWithSurrogateChecking(text: __il::Gc<__il::Il2CppString>);
            inst fn WriteStringFragment(str: __il::Gc<__il::Il2CppString>, offset: i32, count: i32, helperBuffer: __il::Gc<__il::Il2CppArray<char>>);
            inst fn WriteSurrogateChar(lowChar: char, highChar: char);
            inst fn WriteSurrogateCharEntity(lowChar: char, highChar: char);
            inst fn Write_Il2CppArray_i32_i32_0(array: __il::Gc<__il::Il2CppArray<char>>, offset: i32, count: i32) = "Write";
            inst fn Write_Il2CppString1(text: __il::Gc<__il::Il2CppString>) = "Write";
            inst fn _ctor(textWriter: __il::Gc<crate::System::IO::TextWriter>) = ".ctor";
            inst fn get_AttributeValue() -> __il::Gc<__il::Il2CppString>;
            inst fn set_QuoteChar(value: char);
        }
    }
}
