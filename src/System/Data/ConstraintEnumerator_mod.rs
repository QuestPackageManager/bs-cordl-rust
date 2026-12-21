use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ConstraintEnumerator")]
cordl_type! {
    #[il2cpp("System.Data", "ConstraintEnumerator", feature = "System+Data+ConstraintEnumerator")]
    class ConstraintEnumerator: __il::Il2CppObject {
        fields {
            pub _tables: __il::Gc<crate::System::Collections::IEnumerator>,
            pub _constraints: __il::Gc<crate::System::Collections::IEnumerator>,
            pub _currentObject: __il::Gc<crate::System::Data::Constraint>,
        }
        methods {
            inst fn GetConstraint() -> __il::Gc<crate::System::Data::Constraint>;
            inst fn GetNext() -> bool;
            virtual(4) fn IsValidCandidate(constraint: __il::Gc<crate::System::Data::Constraint>) -> bool;
            ctor fn New(dataSet: __il::Gc<crate::System::Data::DataSet>);
            inst fn _ctor(dataSet: __il::Gc<crate::System::Data::DataSet>) = ".ctor";
            inst fn get_CurrentObject() -> __il::Gc<crate::System::Data::Constraint>;
        }
    }
}
