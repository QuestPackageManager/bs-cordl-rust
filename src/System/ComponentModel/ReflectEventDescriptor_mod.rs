use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ReflectEventDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ReflectEventDescriptor", feature = "System+ComponentModel+ReflectEventDescriptor")]
    class ReflectEventDescriptor: crate::System::ComponentModel::EventDescriptor {
        fields {
            pub _type: __il::Gc<crate::System::Type>,
            pub _componentClass: __il::Gc<crate::System::Type>,
            pub _addMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub _removeMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub _realEvent: __il::Gc<crate::System::Reflection::EventInfo>,
            pub _filledMethods: bool,
        }
        methods {
            virtual(11) fn FillAttributes(attributes: __il::Gc<crate::System::Collections::IList>);
            inst fn FillEventInfoAttribute(realEventInfo: __il::Gc<crate::System::Reflection::EventInfo>, attributes: __il::Gc<crate::System::Collections::IList>);
            inst fn FillMethods();
            inst fn FillSingleMethodAttribute(realMethodInfo: __il::Gc<crate::System::Reflection::MethodInfo>, attributes: __il::Gc<crate::System::Collections::IList>);
            ctor fn New(componentClass: __il::Gc<crate::System::Type>, eventInfo: __il::Gc<crate::System::Reflection::EventInfo>);
            inst fn _ctor(componentClass: __il::Gc<crate::System::Type>, eventInfo: __il::Gc<crate::System::Reflection::EventInfo>) = ".ctor";
        }
    }
}
