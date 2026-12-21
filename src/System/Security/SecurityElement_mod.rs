use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+SecurityElement")]
cordl_type! {
    #[il2cpp("System.Security", "SecurityElement", feature = "System+Security+SecurityElement")]
    class SecurityElement: __il::Il2CppObject {
        fields {
            pub text: __il::Gc<__il::Il2CppString>,
            pub tag: __il::Gc<__il::Il2CppString>,
            pub attributes: __il::Gc<crate::System::Collections::ArrayList>,
            pub children: __il::Gc<crate::System::Collections::ArrayList>,
        }
        types {
            #[cfg(feature = "System+Security+SecurityElement+SecurityAttribute")]
            pub SecurityAttribute = crate::System::Security::SecurityElement_SecurityAttribute;
        }
        methods {
            inst fn AddAttribute(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn AddChild(child: __il::Gc<crate::System::Security::SecurityElement>);
            static fn Escape(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetAttribute(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::SecurityElement_SecurityAttribute>;
            static fn IsValidAttributeName(name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsValidAttributeValue(value: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsValidTag(tag: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsValidText(text: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_Il2CppString0(tag: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString1(tag: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            inst fn SearchForChildByTag(tag: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::SecurityElement>;
            inst fn SearchForTextOfLocalName(strLocalName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn ToXml(s: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, level: i32);
            static fn Unescape(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString0(tag: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString1(tag: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Children() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_Tag() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_m_strText(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Security+SecurityElement+SecurityAttribute")]
cordl_type! {
    #[il2cpp("System.Security", "SecurityElement/SecurityAttribute", feature = "System+Security+SecurityElement+SecurityAttribute")]
    class SecurityElement_SecurityAttribute: __il::Il2CppObject {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
