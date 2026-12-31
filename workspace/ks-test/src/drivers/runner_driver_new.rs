use ks_core::lexer::lexer::Lexer;
use ks_core::parser::parser::Parser;
use ks_core::parser::statement::Statement;
use ks_core::{
    compiler::{compiler::Compiler, instructions::Instruction, program::Program},
    kyryl_script::KyrylScript,
};

use ks_global::utils::ks_error::KsError;
use ks_global::utils::ks_result::KsResult;
use ks_std::ks_register_std;
use ks_vm::gcs::{CollectionSlot, GCS, Stack, Variable};
use ks_vm::runner::runner_new::RunnerNew;
use ks_vm::runner::runner_status::RunnerStatus;
use ks_vm::{
    Assign, CallStack, Collection, GVS, KsCall, NativeRegistry, Runner, VM, VMError, VMHelper,
    VMHelperNew, VMResult,
};

use crate::drivers::runner_helper::RunnerHelper;

pub struct RunnerDriverNew {
    path: String,
}

impl RunnerDriverNew {
    pub fn compiler_new_environment(&self, mut kyryl_script: KyrylScript) -> KsResult<Compiler> {
        let statements = kyryl_script.statements(&self.path)?;
        let mut compiler = kyryl_script.take_compiler();

        compiler.compile(statements)?;

        Ok(compiler)
    }

    pub fn runner(instructions: Vec<u8>) -> VMResult<RunnerHelper> {
        let mut gcs = GCS::new();
        let mut runner = RunnerNew::new();

        let vm_helper = VMHelperNew {
            instructions: &instructions,
            gcs: &mut gcs,
            native_call: &mut None,
            runner_id: 0,
        };

        runner.run(vm_helper)?;

        Ok(RunnerHelper::new(runner, gcs))
    }

    pub fn gcs_configured(
        slots: Option<Vec<Option<CollectionSlot>>>,
        free_slots: Option<Vec<usize>>,
    ) -> Option<GCS> {
        let slots = if let Some(slots) = slots {
            slots
        } else {
            Vec::new()
        };

        let free_slots = if let Some(free_slots) = free_slots {
            free_slots
        } else {
            Vec::new()
        };

        Some(GCS { slots, free_slots })
    }

    pub fn runner_configured(
        acc: Option<Stack>,
        stack: Option<Stack>,
        pc: Option<usize>,
        call_stack: Option<Vec<CallStack>>,
        assign: Option<Assign>,
    ) -> Option<RunnerNew> {
        let acc = if let Some(acc) = acc {
            acc
        } else {
            Stack::new()
        };

        let stack = if let Some(stack) = stack {
            stack
        } else {
            Stack::new()
        };

        let pc = if let Some(pc) = pc { pc } else { 0 };

        let call_stack = if let Some(call_stack) = call_stack {
            call_stack
        } else {
            Vec::new()
        };

        let assign = if let Some(assign) = assign {
            assign
        } else {
            Assign::None
        };

        Some(RunnerNew {
            pc,
            acc,
            stack,
            call_stack,
            assign,
            status: RunnerStatus::None,
        })
    }

    pub fn vm(
        runner: Option<RunnerNew>,
        gcs: Option<GCS>,
        instruction: Vec<u8>,
    ) -> VMResult<RunnerHelper> {
        let mut gcs = if let Some(gcs) = gcs { gcs } else { GCS::new() };
        let mut runner = if let Some(runner) = runner {
            runner
        } else {
            RunnerNew::new()
        };

        let vm_helper = VMHelperNew {
            instructions: &instruction,
            gcs: &mut gcs,
            native_call: &mut None,
            runner_id: 0,
        };

        runner.run(vm_helper)?;
        Ok(RunnerHelper::new(runner, gcs))
    }

    pub fn operation_test(
        left: Variable,
        right: Variable,
        result: Variable,
        instruction: Vec<u8>,
    ) -> VMResult<()> {
        let runner = Self::runner_configured(
            Some(Stack::from(vec![left, right])),
            Some(Stack::new()),
            None,
            None,
            None,
        );
        //         let driver = Self::vm(runner, None, instruction)?;
        //
        //         if driver.runner.pc != 1 {
        //             return Err(VMError::from("Wrong pc"));
        //         }
        //
        //         if driver.runner.acc.len() != 1 {
        //             return Err(VMError::from("Wrong acc size"));
        //         }
        //
        //         if driver.runner.acc.variable(0).unwrap() != &2 {
        //             return Err(VMError::from("Acc doesn't have the variable"));
        //         }
        //
        //         let gvs_variable1_left = driver.gvs.storage[0].clone().unwrap();
        //         let gvs_variable1_right = driver.gvs.storage[1].clone().unwrap();
        //         let gvs_variable1_result = driver.gvs.storage[2].clone().unwrap();
        //
        //         if gvs_variable1_left.owners != 1 {
        //             return Err(VMError::from("Left varaible has wrong amount of owners"));
        //         }
        //
        //         if gvs_variable1_right.owners != 1 {
        //             return Err(VMError::from("Right varaible has wrong amount of owners"));
        //         }
        //
        //         if gvs_variable1_result != result {
        //             return Err(VMError::from(format!(
        //                 "Wrong result {:?}",
        //                 gvs_variable1_result
        //             )));
        //         }
        //
        //         Ok(())
        todo!()
    }
}
