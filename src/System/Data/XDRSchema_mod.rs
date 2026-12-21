use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XDRSchema")]
cordl_type! {
    #[il2cpp("System.Data", "XDRSchema", feature = "System+Data+XDRSchema")]
    class XDRSchema: crate::System::Data::XMLSchema {
        fields {
            pub _schemaName: __il::Gc<__il::Il2CppString>,
            pub _schemaUri: __il::Gc<__il::Il2CppString>,
            pub _schemaRoot: __il::Gc<crate::System::Xml::XmlElement>,
            pub _ds: __il::Gc<crate::System::Data::DataSet>,
        }
        types {
            #[cfg(feature = "System+Data+XDRSchema+NameType")]
            pub NameType = crate::System::Data::XDRSchema_NameType;
        }
        methods {
            static fn FindNameType(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::XDRSchema_NameType>;
            inst fn FindTypeNode(node: __il::Gc<crate::System::Xml::XmlElement>) -> __il::Gc<crate::System::Xml::XmlElement>;
            inst fn GetInstanceName(node: __il::Gc<crate::System::Xml::XmlElement>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetMinMax_ByRefMut0(elNode: __il::Gc<crate::System::Xml::XmlElement>, minOccurs: __il::ByRefMut<i32>, maxOccurs: __il::ByRefMut<i32>) = "GetMinMax";
            inst fn GetMinMax__cordl_bool_ByRefMut1(elNode: __il::Gc<crate::System::Xml::XmlElement>, isAttribute: bool, minOccurs: __il::ByRefMut<i32>, maxOccurs: __il::ByRefMut<i32>) = "GetMinMax";
            inst fn HandleColumn(node: __il::Gc<crate::System::Xml::XmlElement>, table: __il::Gc<crate::System::Data::DataTable>);
            inst fn HandleTable(node: __il::Gc<crate::System::Xml::XmlElement>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn HandleTypeNode(typeNode: __il::Gc<crate::System::Xml::XmlElement>, table: __il::Gc<crate::System::Data::DataTable>, tableChildren: __il::Gc<crate::System::Collections::ArrayList>);
            inst fn InstantiateSimpleTable(dataSet: __il::Gc<crate::System::Data::DataSet>, node: __il::Gc<crate::System::Xml::XmlElement>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn InstantiateTable(dataSet: __il::Gc<crate::System::Data::DataSet>, node: __il::Gc<crate::System::Xml::XmlElement>, typeNode: __il::Gc<crate::System::Xml::XmlElement>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn IsTextOnlyContent(node: __il::Gc<crate::System::Xml::XmlElement>) -> bool;
            inst fn IsXDRField(node: __il::Gc<crate::System::Xml::XmlElement>, typeNode: __il::Gc<crate::System::Xml::XmlElement>) -> bool;
            inst fn LoadSchema(schemaRoot: __il::Gc<crate::System::Xml::XmlElement>, ds: __il::Gc<crate::System::Data::DataSet>);
            ctor fn New(ds: __il::Gc<crate::System::Data::DataSet>, fInline: bool);
            inst fn ParseDataType(dt: __il::Gc<__il::Il2CppString>, dtValues: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn _ctor(ds: __il::Gc<crate::System::Data::DataSet>, fInline: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+XDRSchema+NameType")]
cordl_type! {
    #[il2cpp("System.Data", "XDRSchema/NameType", feature = "System+Data+XDRSchema+NameType")]
    class XDRSchema_NameType: __il::Il2CppObject {
        implements {
            crate::System::IComparable,
        }
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(n: __il::Gc<__il::Il2CppString>, t: __il::Gc<crate::System::Type>);
            inst fn _ctor(n: __il::Gc<__il::Il2CppString>, t: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
