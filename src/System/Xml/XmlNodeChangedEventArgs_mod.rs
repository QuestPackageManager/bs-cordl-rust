use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNodeChangedEventArgs")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNodeChangedEventArgs", feature = "System+Xml+XmlNodeChangedEventArgs")]
    class XmlNodeChangedEventArgs: crate::System::EventArgs {
        fields {
            pub action: crate::System::Xml::XmlNodeChangedAction,
            pub node: __il::Gc<crate::System::Xml::XmlNode>,
            pub oldParent: __il::Gc<crate::System::Xml::XmlNode>,
            pub newParent: __il::Gc<crate::System::Xml::XmlNode>,
            pub oldValue: __il::Gc<__il::Il2CppString>,
            pub newValue: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(node: __il::Gc<crate::System::Xml::XmlNode>, oldParent: __il::Gc<crate::System::Xml::XmlNode>, newParent: __il::Gc<crate::System::Xml::XmlNode>, oldValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>, action: crate::System::Xml::XmlNodeChangedAction);
            inst fn _ctor(node: __il::Gc<crate::System::Xml::XmlNode>, oldParent: __il::Gc<crate::System::Xml::XmlNode>, newParent: __il::Gc<crate::System::Xml::XmlNode>, oldValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>, action: crate::System::Xml::XmlNodeChangedAction) = ".ctor";
            inst fn get_Action() -> crate::System::Xml::XmlNodeChangedAction;
        }
    }
}
