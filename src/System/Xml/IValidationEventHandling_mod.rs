use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IValidationEventHandling")]
cordl_type! {
    #[il2cpp("System.Xml", "IValidationEventHandling", feature = "System+Xml+IValidationEventHandling")]
    interface IValidationEventHandling, contract = IValidationEventHandling_Methods {
        methods {
            virtual(1) fn SendEvent(exception: __il::Gc<crate::System::Exception>, severity: crate::System::Xml::Schema::XmlSeverityType);
            virtual(0) fn get_EventHandler() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
