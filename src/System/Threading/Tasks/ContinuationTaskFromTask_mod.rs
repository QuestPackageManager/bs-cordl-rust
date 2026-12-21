use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+ContinuationTaskFromTask")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ContinuationTaskFromTask", feature = "System+Threading+Tasks+ContinuationTaskFromTask")]
    class ContinuationTaskFromTask: crate::System::Threading::Tasks::Task {
        fields {
            pub m_antecedent: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            virtual(13) fn InnerInvoke();
            ctor fn New(antecedent: __il::Gc<crate::System::Threading::Tasks::Task>, action: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions);
            inst fn _ctor(antecedent: __il::Gc<crate::System::Threading::Tasks::Task>, action: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions) = ".ctor";
        }
    }
}
