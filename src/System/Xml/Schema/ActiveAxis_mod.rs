use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ActiveAxis")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ActiveAxis", feature = "System+Xml+Schema+ActiveAxis")]
    class ActiveAxis: __il::Il2CppObject {
        fields {
            pub _currentDepth: i32,
            pub _isActive: bool,
            pub _axisTree: __il::Gc<crate::System::Xml::Schema::Asttree>,
            pub _axisStack: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            virtual(4) fn EndElement(localname: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MoveToAttribute(localname: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MoveToStartElement(localname: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(axisTree: __il::Gc<crate::System::Xml::Schema::Asttree>);
            inst fn Reactivate();
            inst fn _ctor(axisTree: __il::Gc<crate::System::Xml::Schema::Asttree>) = ".ctor";
            inst fn get_CurrentDepth() -> i32;
        }
    }
}
