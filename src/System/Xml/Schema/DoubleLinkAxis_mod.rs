use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+DoubleLinkAxis")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "DoubleLinkAxis", feature = "System+Xml+Schema+DoubleLinkAxis")]
    class DoubleLinkAxis: crate::MS::Internal::Xml::XPath::Axis {
        fields {
            pub next: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>,
        }
        methods {
            static fn ConvertTree(axis: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>) -> __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>;
            ctor fn New(axis: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>, inputaxis: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>);
            inst fn _ctor(axis: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>, inputaxis: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>) = ".ctor";
            inst fn get_Next() -> __il::Gc<crate::MS::Internal::Xml::XPath::Axis>;
            inst fn set_Next(value: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>);
        }
    }
}
