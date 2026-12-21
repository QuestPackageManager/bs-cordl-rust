use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+AxisStack")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "AxisStack", feature = "System+Xml+Schema+AxisStack")]
    class AxisStack: __il::Il2CppObject {
        fields {
            pub _stack: __il::Gc<crate::System::Collections::ArrayList>,
            pub _subtree: __il::Gc<crate::System::Xml::Schema::ForwardAxis>,
            pub _parent: __il::Gc<crate::System::Xml::Schema::ActiveAxis>,
        }
        methods {
            static fn Equal(thisname: __il::Gc<__il::Il2CppString>, thisURN: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MoveToAttribute(name: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>, depth: i32) -> bool;
            inst fn MoveToChild(name: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>, depth: i32) -> bool;
            inst fn MoveToParent(name: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>, depth: i32);
            ctor fn New(faxis: __il::Gc<crate::System::Xml::Schema::ForwardAxis>, parent: __il::Gc<crate::System::Xml::Schema::ActiveAxis>);
            inst fn Pop();
            inst fn Push(depth: i32);
            inst fn _ctor(faxis: __il::Gc<crate::System::Xml::Schema::ForwardAxis>, parent: __il::Gc<crate::System::Xml::Schema::ActiveAxis>) = ".ctor";
            inst fn get_Length() -> i32;
            inst fn get_Subtree() -> __il::Gc<crate::System::Xml::Schema::ForwardAxis>;
        }
    }
}
