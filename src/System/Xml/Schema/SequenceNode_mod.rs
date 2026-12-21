use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SequenceNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SequenceNode", feature = "System+Xml+Schema+SequenceNode")]
    class SequenceNode: crate::System::Xml::Schema::InteriorNode {
        types {
            #[cfg(feature = "System+Xml+Schema+SequenceNode+SequenceConstructPosContext")]
            pub SequenceConstructPosContext = crate::System::Xml::Schema::SequenceNode_SequenceConstructPosContext;
        }
        methods {
            virtual(5) fn ConstructPos(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>);
            virtual(4) fn ExpandTree(parent: __il::Gc<crate::System::Xml::Schema::InteriorNode>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_IsNullable() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+SequenceNode+SequenceConstructPosContext")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SequenceNode/SequenceConstructPosContext", feature = "System+Xml+Schema+SequenceNode+SequenceConstructPosContext")]
    struct SequenceNode_SequenceConstructPosContext {
        fields {
            pub this_: __il::Gc<crate::System::Xml::Schema::SequenceNode>,
            pub firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>,
            pub lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>,
            pub lastposLeft: __il::Gc<crate::System::Xml::Schema::BitSet>,
            pub firstposRight: __il::Gc<crate::System::Xml::Schema::BitSet>,
        }
        methods {
            inst fn _ctor(node: __il::Gc<crate::System::Xml::Schema::SequenceNode>, firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>) = ".ctor";
        }
    }
}
