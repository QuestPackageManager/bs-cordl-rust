use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlChildEnumerator")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlChildEnumerator", feature = "System+Xml+XmlChildEnumerator")]
    class XmlChildEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub container: __il::Gc<crate::System::Xml::XmlNode>,
            pub child: __il::Gc<crate::System::Xml::XmlNode>,
            pub isFirst: bool,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(container: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(container: __il::Gc<crate::System::Xml::XmlNode>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Xml::XmlNode>;
        }
    }
}
