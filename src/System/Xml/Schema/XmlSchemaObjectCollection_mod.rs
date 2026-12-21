use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObjectCollection")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObjectCollection", feature = "System+Xml+Schema+XmlSchemaObjectCollection")]
    class XmlSchemaObjectCollection: crate::System::Collections::CollectionBase {
        fields {
            pub parent: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>,
        }
        methods {
            inst fn Add_XmlSchemaObject0(item: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) -> i32 = "Add";
            inst fn Add_XmlSchemaObjectCollection1(collToAdd: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>) = "Add";
            inst fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectEnumerator>;
            inst fn Insert(index: i32, item: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            ctor fn New();
            virtual(22) fn OnClear();
            virtual(21) fn OnInsert(index: i32, item: __il::Gc<__il::Il2CppObject>);
            virtual(23) fn OnRemove(index: i32, item: __il::Gc<__il::Il2CppObject>);
            virtual(20) fn OnSet(index: i32, oldValue: __il::Gc<__il::Il2CppObject>, newValue: __il::Gc<__il::Il2CppObject>);
            inst fn Remove(item: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn _ctor() = ".ctor";
            virtual(29) fn get_Item(index: i32) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            virtual(30) fn set_Item(index: i32, value: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
        }
    }
}
