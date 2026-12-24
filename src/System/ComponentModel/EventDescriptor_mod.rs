use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+EventDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "EventDescriptor", feature = "System+ComponentModel+EventDescriptor")]
    class EventDescriptor: crate::System::ComponentModel::MemberDescriptor, contract = EventDescriptor_Methods {
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
        }
    }
}
