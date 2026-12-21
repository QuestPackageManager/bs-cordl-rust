use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SelectorActiveAxis")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SelectorActiveAxis", feature = "System+Xml+Schema+SelectorActiveAxis")]
    class SelectorActiveAxis: crate::System::Xml::Schema::ActiveAxis {
        fields {
            pub cs: __il::Gc<crate::System::Xml::Schema::ConstraintStruct>,
            pub KSs: __il::Gc<crate::System::Collections::ArrayList>,
            pub KSpointer: i32,
        }
        methods {
            virtual(4) fn EndElement(localname: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(axisTree: __il::Gc<crate::System::Xml::Schema::Asttree>, cs: __il::Gc<crate::System::Xml::Schema::ConstraintStruct>);
            inst fn PopKS() -> __il::Gc<crate::System::Xml::Schema::KeySequence>;
            inst fn PushKS(errline: i32, errcol: i32) -> i32;
            inst fn _ctor(axisTree: __il::Gc<crate::System::Xml::Schema::Asttree>, cs: __il::Gc<crate::System::Xml::Schema::ConstraintStruct>) = ".ctor";
            inst fn get_lastDepth() -> i32;
        }
    }
}
