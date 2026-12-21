use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+LocatedActiveAxis")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "LocatedActiveAxis", feature = "System+Xml+Schema+LocatedActiveAxis")]
    class LocatedActiveAxis: crate::System::Xml::Schema::ActiveAxis {
        fields {
            pub column: i32,
            pub isMatched: bool,
            pub Ks: __il::Gc<crate::System::Xml::Schema::KeySequence>,
        }
        methods {
            ctor fn New(astfield: __il::Gc<crate::System::Xml::Schema::Asttree>, ks: __il::Gc<crate::System::Xml::Schema::KeySequence>, column: i32);
            inst fn Reactivate(ks: __il::Gc<crate::System::Xml::Schema::KeySequence>);
            inst fn _ctor(astfield: __il::Gc<crate::System::Xml::Schema::Asttree>, ks: __il::Gc<crate::System::Xml::Schema::KeySequence>, column: i32) = ".ctor";
            inst fn get_Column() -> i32;
        }
    }
}
