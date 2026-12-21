use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+ContinuationTaskFromResultTask_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ContinuationTaskFromResultTask`1", feature = "System+Threading+Tasks+ContinuationTaskFromResultTask_1")]
    class ContinuationTaskFromResultTask_1<TAntecedentResult>: crate::System::Threading::Tasks::Task {
        fields {
            pub m_antecedent: __il::Gc<crate::System::Threading::Tasks::Task_1<TAntecedentResult>>,
        }
        methods {
            virtual(13) fn InnerInvoke();
            ctor fn New(antecedent: __il::Gc<crate::System::Threading::Tasks::Task_1<TAntecedentResult>>, action: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions);
            inst fn _ctor(antecedent: __il::Gc<crate::System::Threading::Tasks::Task_1<TAntecedentResult>>, action: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions) = ".ctor";
        }
    }
}
