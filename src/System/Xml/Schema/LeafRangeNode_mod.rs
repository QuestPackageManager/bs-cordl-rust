use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+LeafRangeNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "LeafRangeNode", feature = "System+Xml+Schema+LeafRangeNode")]
    class LeafRangeNode: crate::System::Xml::Schema::LeafNode {
        fields {
            pub min: crate::System::Decimal,
            pub max: crate::System::Decimal,
            pub nextIteration: __il::Gc<crate::System::Xml::Schema::BitSet>,
        }
        methods {
            virtual(4) fn ExpandTree(parent: __il::Gc<crate::System::Xml::Schema::InteriorNode>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>);
            ctor fn New_Decimal0(min: crate::System::Decimal, max: crate::System::Decimal);
            ctor fn New_i32_Decimal1(pos: i32, min: crate::System::Decimal, max: crate::System::Decimal);
            inst fn _ctor_Decimal0(min: crate::System::Decimal, max: crate::System::Decimal) = ".ctor";
            inst fn _ctor_i32_Decimal1(pos: i32, min: crate::System::Decimal, max: crate::System::Decimal) = ".ctor";
            virtual(7) fn get_IsRangeNode() -> bool;
            inst fn get_Max() -> crate::System::Decimal;
            inst fn get_Min() -> crate::System::Decimal;
            inst fn get_NextIteration() -> __il::Gc<crate::System::Xml::Schema::BitSet>;
            inst fn set_NextIteration(value: __il::Gc<crate::System::Xml::Schema::BitSet>);
        }
    }
}
