use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaBuilder")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaBuilder", feature = "System+Xml+Schema+SchemaBuilder")]
    class SchemaBuilder: __il::Il2CppObject, contract = SchemaBuilder_Methods {
        methods {
            abstract(10) fn EndChildren();
            abstract(6) fn IsContentParsed() -> bool;
            ctor fn New();
            abstract(5) fn ProcessAttribute(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            abstract(8) fn ProcessCData(value: __il::Gc<__il::Il2CppString>);
            abstract(4) fn ProcessElement(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            abstract(7) fn ProcessMarkup(markup: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlNode>>>);
            abstract(9) fn StartChildren();
            inst fn _ctor() = ".ctor";
        }
    }
}
