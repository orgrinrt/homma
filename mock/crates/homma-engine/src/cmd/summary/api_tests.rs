//! The API-first call over stand-ins for the API and for the run of the product. No key here is
//! real and no request leaves the machine.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use homma_core::model::ModelApiError;

use super::{Api, ApiFirst, Key, Notice};
use crate::cmd::ask::answer;
use crate::cmd::ask::cache::{Asker, Cache};
use crate::cmd::summary::{BYTES_PER_TOKEN, Budget, OneShot};

/// A made-up key no real one looks like, searched for in every text the calls make.
const SENTINEL: &str = "sk-test-sentinel-4d8e2b6a1c90";

/// The stand-in for the API: answers from a queue and counts its calls and the keys it was handed.
#[derive(Clone, Debug, Default)]
struct FakeApi {
    replies: Rc<RefCell<Vec<Result<String, ModelApiError>>>>,
    calls:   Rc<Cell<usize>>,
    keys:    Rc<RefCell<Vec<String>>>,
}

impl FakeApi {
    fn answering(replies: Vec<Result<String, ModelApiError>>) -> Self {
        Self {
            replies: Rc::new(RefCell::new(replies)),
            ..Self::default()
        }
    }
}

impl Api for FakeApi {
    fn ask(&self, key: &Key, _: &str, _: &str, _: u32) -> Result<String, ModelApiError> {
        self.calls.set(self.calls.get() + 1);
        self.keys.borrow_mut().push(key.expose().to_string());
        let mut r = self.replies.borrow_mut();
        if r.is_empty() {
            Err(ModelApiError::Fault("no reply left".to_string()))
        } else {
            r.remove(0)
        }
    }
}

/// The stand-in for the run of the product: answers from a queue and counts its runs.
#[derive(Clone, Debug, Default)]
struct Product {
    replies: Rc<RefCell<Vec<Result<String, String>>>>,
    runs:    Rc<Cell<usize>>,
}

impl Product {
    fn answering(replies: Vec<Result<String, String>>) -> Self {
        Self {
            replies: Rc::new(RefCell::new(replies)),
            ..Self::default()
        }
    }
}

impl OneShot for Product {
    fn ask(&self, _: &str, _: &str) -> Result<String, String> {
        self.runs.set(self.runs.get() + 1);
        let mut r = self.replies.borrow_mut();
        if r.is_empty() { Err("no reply left".to_string()) } else { r.remove(0) }
    }
}

/// The lines said, in order.
#[derive(Clone, Debug, Default)]
struct Said(Rc<RefCell<Vec<String>>>);

impl Notice for Said {
    fn say(&self, line: &str) {
        self.0.borrow_mut().push(line.to_string());
    }
}

const VAR: &str = "HOMMA_TEST_KEY_VARIABLE";

fn call(
    api: &FakeApi,
    product: &Product,
    said: &Said,
    key: Option<&str>,
) -> ApiFirst<FakeApi, Product, Said> {
    ApiFirst::new(
        api.clone(),
        product.clone(),
        said.clone(),
        key.map(|k| Key(k.to_string())),
        VAR.to_string(),
    )
}

const GOOD: &str = "- line 1: the answer";

#[test]
fn with_the_key_absent_the_call_falls_back_and_says_so_once() {
    let (api, product, said) = (
        FakeApi::answering(vec![Ok(GOOD.into())]),
        Product::answering(vec![Ok("- line 1: from the product".into()); 2]),
        Said::default(),
    );
    let model = call(&api, &product, &said, None);
    assert_eq!(model.ask("s", "c").unwrap(), "- line 1: from the product");
    assert_eq!(model.ask("s", "c").unwrap(), "- line 1: from the product");
    assert_eq!(api.calls.get(), 0, "no key, no request");
    assert_eq!(product.runs.get(), 2);
    let said = said.0.borrow();
    assert_eq!(said.len(), 1, "one line for the run: {said:?}");
    assert!(
        said[0].contains("fell back") && said[0].contains(VAR),
        "{said:?}"
    );
    assert!(!said[0].contains('\n'));
    // The control: with the key, the same call asks the API and says nothing.
    let (api, product, said) = (
        FakeApi::answering(vec![Ok(GOOD.into())]),
        Product::default(),
        Said::default(),
    );
    assert_eq!(
        call(&api, &product, &said, Some("a-made-up-key"))
            .ask("s", "c")
            .unwrap(),
        GOOD
    );
    assert_eq!(api.calls.get(), 1);
    assert!(said.0.borrow().is_empty());
}

#[test]
fn with_the_credits_out_the_call_falls_back_says_so_and_asks_the_api_no_more() {
    let (api, product, said) = (
        FakeApi::answering(vec![Err(ModelApiError::CreditsOut(
            "400 invalid_request_error: credit balance is too low".into(),
        ))]),
        Product::answering(vec![Ok("- line 1: from the product".into()); 2]),
        Said::default(),
    );
    let model = call(&api, &product, &said, Some("a-made-up-key"));
    assert_eq!(model.ask("s", "c").unwrap(), "- line 1: from the product");
    assert_eq!(model.ask("s", "c").unwrap(), "- line 1: from the product");
    assert_eq!(api.calls.get(), 1, "the second call does not ask again");
    assert_eq!(product.runs.get(), 2);
    let said = said.0.borrow();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].contains("fell back") && said[0].contains("credit balance is too low"),
        "{said:?}"
    );
}

#[test]
fn with_the_api_unreachable_the_call_falls_back_and_says_so() {
    let (api, product, said) = (
        FakeApi::answering(vec![Err(ModelApiError::Unreachable("no route".into()))]),
        Product::answering(vec![Ok("- line 1: from the product".into())]),
        Said::default(),
    );
    let model = call(&api, &product, &said, Some("a-made-up-key"));
    assert_eq!(model.ask("s", "c").unwrap(), "- line 1: from the product");
    let said = said.0.borrow();
    assert!(said.len() == 1 && said[0].contains("no route"), "{said:?}");
}

#[test]
fn a_fault_is_said_and_does_not_fall_back() {
    let (api, product, said) = (
        FakeApi::answering(vec![Err(ModelApiError::Fault(
            "401 authentication_error: invalid x-api-key".into(),
        ))]),
        Product::answering(vec![Ok(GOOD.into())]),
        Said::default(),
    );
    let got = call(&api, &product, &said, Some("a-made-up-key")).ask("s", "c");
    let why = got.unwrap_err();
    assert!(why.contains("authentication_error"), "{why}");
    assert_eq!(product.runs.get(), 0, "a fault does not spend the plan");
    assert!(
        said.0.borrow().is_empty(),
        "the fault is the error, said once"
    );
}

#[test]
fn with_the_api_answering_the_answer_is_used_and_the_product_is_not_run() {
    let (api, product, said) = (
        FakeApi::answering(vec![Ok(GOOD.into())]),
        Product::answering(vec![Ok("- line 1: from the product".into())]),
        Said::default(),
    );
    assert_eq!(
        call(&api, &product, &said, Some("the-key"))
            .ask("s", "c")
            .unwrap(),
        GOOD
    );
    assert_eq!(product.runs.get(), 0);
    assert_eq!(api.calls.get(), 1);
    assert_eq!(api.keys.borrow().as_slice(), ["the-key"]);
}

#[test]
fn a_call_over_the_size_goes_to_the_product_and_one_under_it_to_the_api() {
    let over = "x".repeat(Budget::DEFAULT.request * BYTES_PER_TOKEN + 1);
    let (api, product, said) = (
        FakeApi::answering(vec![Ok(GOOD.into()); 2]),
        Product::answering(vec![Ok("- line 1: from the product".into())]),
        Said::default(),
    );
    let model = call(&api, &product, &said, Some("a-made-up-key"));
    assert_eq!(model.ask("s", &over).unwrap(), "- line 1: from the product");
    assert_eq!(api.calls.get(), 0, "over the size, the API is not asked");
    assert!(said.0.borrow().is_empty(), "it is no fall back, so no line");
    // The control: at the size it is, the API is asked.
    let at = "x".repeat(Budget::DEFAULT.request * BYTES_PER_TOKEN - 1);
    assert_eq!(model.ask("s", &at).unwrap(), GOOD);
    assert_eq!(api.calls.get(), 1);
}

/// Every file under `dir`, its path and its text.
fn files_under(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(files_under(&p));
        } else {
            out.push((
                p.display().to_string(),
                std::fs::read_to_string(&p).unwrap_or_default(),
            ));
        }
    }
    out
}

const ASKER: Asker<'static> = Asker {
    command: "claude",
    model:   "haiku",
};

#[test]
fn an_empty_answer_from_either_path_is_an_error_and_is_never_cached() {
    // The API's empty answer.
    let dir = tempfile::tempdir().unwrap();
    let (api, product, said) = (
        FakeApi::answering(vec![Ok("  \n".into())]),
        Product::default(),
        Said::default(),
    );
    let model = call(&api, &product, &said, Some("a-made-up-key"));
    assert!(answer(&model, ASKER, &Cache::at(dir.path().into()), "q", "alpha\n").is_err());
    assert!(
        files_under(dir.path()).is_empty(),
        "{:?}",
        files_under(dir.path())
    );

    // The product's empty answer, the key absent.
    let dir = tempfile::tempdir().unwrap();
    let (api, product, said) = (
        FakeApi::default(),
        Product::answering(vec![Ok(String::new())]),
        Said::default(),
    );
    let model = call(&api, &product, &said, None);
    assert!(model.ask("s", "c").is_err());
    assert!(answer(&model, ASKER, &Cache::at(dir.path().into()), "q", "alpha\n").is_err());
    assert!(files_under(dir.path()).is_empty());

    // The control: answers with lines are cached, so the walk would see an entry.
    let dir = tempfile::tempdir().unwrap();
    let (api, product, said) = (
        FakeApi::answering(vec![
            Ok("=== chunk 1 ===\n- line 1: a".into()),
            Ok("- line 1: a\nAnswer: a".into()),
        ]),
        Product::default(),
        Said::default(),
    );
    let model = call(&api, &product, &said, Some("a-made-up-key"));
    answer(&model, ASKER, &Cache::at(dir.path().into()), "q", "alpha\n").unwrap();
    assert_eq!(files_under(dir.path()).len(), 2);
}

#[test]
fn the_key_is_in_no_output_error_note_or_cache_file() {
    let leak = |s: &str| format!("{s} invalid x-api-key: {SENTINEL}");
    let mut seen: Vec<String> = Vec::new();
    for reply in [
        Err(ModelApiError::Fault(leak("401 authentication_error:"))),
        Err(ModelApiError::CreditsOut(leak("402 billing_error:"))),
        Err(ModelApiError::Unreachable(leak("no route:"))),
        Ok(format!("- line 1: said {SENTINEL}")),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (api, product, said) = (
            FakeApi::answering(vec![reply; 2]),
            Product::answering(vec![
                Ok("=== chunk 1 ===\n- line 1: a".into()),
                Ok("- line 1: a\nAnswer: a".into()),
            ]),
            Said::default(),
        );
        let model = call(&api, &product, &said, Some(SENTINEL));
        let got = answer(&model, ASKER, &Cache::at(dir.path().into()), "q", "alpha\n");
        seen.push(format!("{got:?}"));
        seen.extend(said.0.borrow().iter().cloned());
        for (path, text) in files_under(dir.path()) {
            seen.push(path);
            seen.push(text);
        }
    }
    seen.push(format!("{:?}", Key(SENTINEL.to_string())));
    let quiet = call(
        &FakeApi::default(),
        &Product::default(),
        &Said::default(),
        Some(SENTINEL),
    );
    seen.push(format!("{quiet:?}"));
    assert!(seen.len() > 8, "the walk saw something: {}", seen.len());
    for text in &seen {
        assert!(!text.contains(SENTINEL), "the key is in: {text}");
    }
    // The control: the sentinel is what the stand-in leaks, and the leak reached the scrub.
    assert!(seen.iter().any(|t| t.contains("[key]")), "{seen:?}");
}

#[test]
fn the_keys_debug_form_shows_nothing_of_it() {
    assert_eq!(format!("{:?}", Key(SENTINEL.to_string())), "Key(..)");
}

#[test]
fn a_key_comes_from_the_variable_named_and_from_no_other() {
    assert!(Key::from_env("HOMMA_TEST_VARIABLE_THAT_IS_NEVER_SET_7c1").is_none());
    // The control: a variable every process has is a key by this reading.
    assert!(Key::from_env("PATH").is_some());
}
