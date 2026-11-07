//! In-memory storage adapter; all binding/ranking/contracts use production code.
use serde_json::Value;
use std::{collections::BTreeMap, sync::Mutex};
use webjit_functions::{Catalog, Function, Origin, ProgramEvidence};
use webjit_program::{FunctionBody, FunctionLibrary, FunctionPlan};
#[derive(Default)]
pub struct Programs {
    functions: Mutex<Vec<Function>>,
}
impl Programs {
    pub fn insert(
        &self,
        url: &str,
        task: &str,
        source: &str,
        proof: &BTreeMap<String, String>,
    ) -> String {
        self.insert_with_reports(url, task, source, proof, &[])
    }
    pub fn insert_with_reports(
        &self,
        url: &str,
        task: &str,
        source: &str,
        proof: &BTreeMap<String, String>,
        reports: &[Value],
    ) -> String {
        let evidence = ProgramEvidence {
            url: url.into(),
            platform: None,
            proof: proof.clone(),
            result: None,
            page_types: Default::default(),
        };
        let f = webjit_functions::from_program(
            task,
            source,
            webjit_functions::goal_slots(task, source).unwrap(),
            &[],
            &evidence,
            reports,
        )
        .unwrap();
        let id = f.id.clone();
        self.functions.lock().unwrap().push(f);
        id
    }
    fn catalog(&self) -> Catalog {
        Catalog::new(self.functions.lock().unwrap().clone(), BTreeMap::new()).unwrap()
    }
}
impl FunctionLibrary for Programs {
    fn prelude(&self, url: &str, task: &str) -> Result<String, String> {
        Ok(self.catalog().prelude_for(url, task, None, 100))
    }
    fn search(&self, url: &str, task: &str, query: &str, k: usize) -> Result<Value, String> {
        Ok(self.catalog().descriptions(url, task, query, k))
    }
    fn resolve(
        &self,
        url: &str,
        _: &str,
        id: &str,
        args: &BTreeMap<String, Value>,
    ) -> Result<FunctionPlan, String> {
        let catalog = self.catalog();
        let f = catalog.resolve(id).ok_or("unknown function")?;
        let bound = f
            .bind(
                &webjit_core::url::site_key(url).map_err(|e| e.to_string())?,
                args,
            )
            .map_err(|e| e.to_string())?;
        let source = webjit_functions::bind_program(f, &bound).map_err(|e| e.to_string())?;
        let Origin::Program { evidence, .. } = &f.origin else {
            unreachable!()
        };
        Ok(FunctionPlan {
            id: f.id.clone(),
            name: f.name.clone(),
            writes: f.contract.write_kinds.clone(),
            body: FunctionBody::Program {
                source,
                proof: serde_json::from_value(evidence["proof"].clone()).unwrap(),
            },
        })
    }
    fn record(&self, _: &str, id: &str, success: bool, _: Option<&str>) -> Result<(), String> {
        let mut functions = self.functions.lock().unwrap();
        let f = functions.iter_mut().find(|f| f.id == id).unwrap();
        if success {
            f.stats.successes += 1;
        } else {
            f.stats.failures += 1;
        }
        Ok(())
    }
}
