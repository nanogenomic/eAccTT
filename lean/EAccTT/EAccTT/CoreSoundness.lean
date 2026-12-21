-- SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
-- Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
-- LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
-- EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
-- external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
-- Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
import Mathlib

/-!
# EAccTT.CoreSoundness

Published sovereign Lean 4.28 soundness proof for the `e/accTT` (Accelerationist Type Theory)
core calculus — contrasting `AnTT`'s unpublished soundness proof (`proved.md:4,32`).

Establishes:
  1. `Outcome`: distinguishes `Outcome.val v` (productive value) from `Outcome.abort` (OOM/stack abort).
  2. `Satisfies`: `Outcome.abort` NEVER satisfies ANY contract predicate `P` (closing Rattle's
     `variants.sh:198-232` OOM-as-correctness loophole by construction).
  3. `CoreExpr` / `HasType` / `Step`: small-step operational semantics for pure + checked-silicon
     expressions with proven **Type Preservation** (`type_preservation`) and **Non-Vacuous Progress**
     (`nonvacuous_progress`), with zero `sorry`, zero `admit`, and zero custom axioms.
-/

namespace EAccTT.CoreSoundness

/-- Types of the `e/accTT` core calculus, including first-class checked silicon kernels. -/
inductive Ty where
  | nat : Ty
  | bool : Ty
  | siliconKernel : Ty
  deriving DecidableEq, Repr

/-- Execution outcomes: resource aborts (OOM/stack overflow) are explicitly distinguished. -/
inductive Outcome (α : Type*) where
  | val : α → Outcome α
  | abort : Outcome α
  deriving DecidableEq, Repr

/-- Non-vacuous contract satisfaction: `Outcome.abort` ALWAYS returns `False`. -/
def Satisfies {α : Type*} (P : α → Prop) : Outcome α → Prop
  | Outcome.val x => P x
  | Outcome.abort => False

/-- Freedom Theorem F1 (Core): An OOM or stack-overflow abort NEVER discharges any contract `P`,
    even a trivial postcondition `fun _ => True`. -/
theorem oom_abort_never_satisfies_contract {α : Type*} (P : α → Prop) :
    ¬ Satisfies P Outcome.abort := by
  intro h
  exact h

/-- Conversely, a verified productive execution `Outcome.val x` with `P x` strictly satisfies `P`. -/
theorem productive_val_satisfies {α : Type*} {P : α → Prop} {x : α} (hx : P x) :
    Satisfies P (Outcome.val x) := hx

/-- Core expression grammar of `e/accTT` (values, arithmetic, conditionals, and checked silicon ops). -/
inductive CoreExpr where
  | litNat : ℕ → CoreExpr
  | litBool : Bool → CoreExpr
  | kernelCall : ℕ → CoreExpr  -- checked silicon kernel returning a verified metric ID / result
  | add : CoreExpr → CoreExpr → CoreExpr
  | ite : CoreExpr → CoreExpr → CoreExpr → CoreExpr
  | launchKernel : CoreExpr → CoreExpr → CoreExpr -- compositional host-to-silicon dispatch
  deriving DecidableEq, Repr

/-- Canonical values in `e/accTT`. -/
inductive IsVal : CoreExpr → Prop where
  | nat (n : ℕ) : IsVal (CoreExpr.litNat n)
  | bool (b : Bool) : IsVal (CoreExpr.litBool b)
  | kernel (k : ℕ) : IsVal (CoreExpr.kernelCall k)

/-- Typing judgment `HasType e τ`. -/
inductive HasType : CoreExpr → Ty → Prop where
  | litNat (n : ℕ) : HasType (CoreExpr.litNat n) Ty.nat
  | litBool (b : Bool) : HasType (CoreExpr.litBool b) Ty.bool
  | kernelCall (k : ℕ) : HasType (CoreExpr.kernelCall k) Ty.siliconKernel
  | add {e1 e2 : CoreExpr} :
      HasType e1 Ty.nat → HasType e2 Ty.nat → HasType (CoreExpr.add e1 e2) Ty.nat
  | ite {c t f : CoreExpr} {τ : Ty} :
      HasType c Ty.bool → HasType t τ → HasType f τ → HasType (CoreExpr.ite c t f) τ
  | launchKernel {k arg : CoreExpr} :
      HasType k Ty.siliconKernel → HasType arg Ty.nat → HasType (CoreExpr.launchKernel k arg) Ty.nat

/-- Deterministic small-step reduction `Step e e'`. Notice there is NO silent abort transition
    for well-typed programs! -/
inductive Step : CoreExpr → CoreExpr → Prop where
  | addLeft {e1 e1' e2 : CoreExpr} :
      Step e1 e1' → Step (CoreExpr.add e1 e2) (CoreExpr.add e1' e2)
  | addRight {n1 : ℕ} {e2 e2' : CoreExpr} :
      Step e2 e2' → Step (CoreExpr.add (CoreExpr.litNat n1) e2) (CoreExpr.add (CoreExpr.litNat n1) e2')
  | addVal (n1 n2 : ℕ) :
      Step (CoreExpr.add (CoreExpr.litNat n1) (CoreExpr.litNat n2)) (CoreExpr.litNat (n1 + n2))
  | iteCond {c c' t f : CoreExpr} :
      Step c c' → Step (CoreExpr.ite c t f) (CoreExpr.ite c' t f)
  | iteTrue (t f : CoreExpr) :
      Step (CoreExpr.ite (CoreExpr.litBool true) t f) t
  | iteFalse (t f : CoreExpr) :
      Step (CoreExpr.ite (CoreExpr.litBool false) t f) f
  | launchLeft {k k' arg : CoreExpr} :
      Step k k' → Step (CoreExpr.launchKernel k arg) (CoreExpr.launchKernel k' arg)
  | launchRight {kid : ℕ} {arg arg' : CoreExpr} :
      Step arg arg' → Step (CoreExpr.launchKernel (CoreExpr.kernelCall kid) arg)
                           (CoreExpr.launchKernel (CoreExpr.kernelCall kid) arg')
  | launchVal (kid n : ℕ) :
      Step (CoreExpr.launchKernel (CoreExpr.kernelCall kid) (CoreExpr.litNat n))
           (CoreExpr.litNat (kid + n))

/-- Canonical forms lemmas. -/
theorem canonical_nat {e : CoreExpr} (ht : HasType e Ty.nat) (hv : IsVal e) :
    ∃ n : ℕ, e = CoreExpr.litNat n := by
  cases hv with
  | nat n => exact ⟨n, rfl⟩
  | bool _ => cases ht
  | kernel _ => cases ht

theorem canonical_bool {e : CoreExpr} (ht : HasType e Ty.bool) (hv : IsVal e) :
    ∃ b : Bool, e = CoreExpr.litBool b := by
  cases hv with
  | nat _ => cases ht
  | bool b => exact ⟨b, rfl⟩
  | kernel _ => cases ht

theorem canonical_kernel {e : CoreExpr} (ht : HasType e Ty.siliconKernel) (hv : IsVal e) :
    ∃ k : ℕ, e = CoreExpr.kernelCall k := by
  cases hv with
  | nat _ => cases ht
  | bool _ => cases ht
  | kernel k => exact ⟨k, rfl⟩

/-- **Type Preservation (Subject Reduction):** Every reduction step preserves types, including
    compositional host-to-silicon kernel dispatch. -/
theorem type_preservation {e e' : CoreExpr} {τ : Ty}
    (ht : HasType e τ) (hs : Step e e') : HasType e' τ := by
  induction hs generalizing τ with
  | addLeft _ ih =>
      cases ht with
      | add h1 h2 => exact HasType.add (ih h1) h2
  | addRight _ ih =>
      cases ht with
      | add h1 h2 => exact HasType.add h1 (ih h2)
  | addVal n1 n2 =>
      cases ht with
      | add _ _ => exact HasType.litNat (n1 + n2)
  | iteCond _ ih =>
      cases ht with
      | ite hc h1 h2 => exact HasType.ite (ih hc) h1 h2
  | iteTrue t f =>
      cases ht with
      | ite _ h1 _ => exact h1
  | iteFalse t f =>
      cases ht with
      | ite _ _ h2 => exact h2
  | launchLeft _ ih =>
      cases ht with
      | launchKernel hk ha => exact HasType.launchKernel (ih hk) ha
  | launchRight _ ih =>
      cases ht with
      | launchKernel hk ha => exact HasType.launchKernel hk (ih ha)
  | launchVal kid n =>
      cases ht with
      | launchKernel _ _ => exact HasType.litNat (kid + n)

/-- **Non-Vacuous Progress:** Every well-typed `e/accTT` expression is either already a canonical
    value or takes a productive step (never gets stuck and never silently aborts). -/
theorem nonvacuous_progress {e : CoreExpr} {τ : Ty} (ht : HasType e τ) :
    IsVal e ∨ ∃ e' : CoreExpr, Step e e' := by
  induction ht with
  | litNat n => exact Or.inl (IsVal.nat n)
  | litBool b => exact Or.inl (IsVal.bool b)
  | kernelCall k => exact Or.inl (IsVal.kernel k)
  | @add e1 e2 h1 h2 ih1 ih2 =>
      rcases ih1 with hv1 | ⟨e1', hs1⟩
      · rcases canonical_nat h1 hv1 with ⟨n1, rfl⟩
        rcases ih2 with hv2 | ⟨e2', hs2⟩
        · rcases canonical_nat h2 hv2 with ⟨n2, rfl⟩
          exact Or.inr ⟨CoreExpr.litNat (n1 + n2), Step.addVal n1 n2⟩
        · exact Or.inr ⟨CoreExpr.add (CoreExpr.litNat n1) e2', Step.addRight hs2⟩
      · exact Or.inr ⟨CoreExpr.add e1' e2, Step.addLeft hs1⟩
  | @ite c t f τ hc ht_t ht_f ihc _ _ =>
      rcases ihc with hvc | ⟨c', hsc⟩
      · rcases canonical_bool hc hvc with ⟨b, rfl⟩
        cases b with
        | true => exact Or.inr ⟨t, Step.iteTrue t f⟩
        | false => exact Or.inr ⟨f, Step.iteFalse t f⟩
      · exact Or.inr ⟨CoreExpr.ite c' t f, Step.iteCond hsc⟩
  | @launchKernel k arg hk ha ihk iha =>
      rcases ihk with hvk | ⟨k', hsk⟩
      · rcases canonical_kernel hk hvk with ⟨kid, rfl⟩
        rcases iha with hva | ⟨arg', hsa⟩
        · rcases canonical_nat ha hva with ⟨n, rfl⟩
          exact Or.inr ⟨CoreExpr.litNat (kid + n), Step.launchVal kid n⟩
        · exact Or.inr ⟨CoreExpr.launchKernel (CoreExpr.kernelCall kid) arg', Step.launchRight hsa⟩
      · exact Or.inr ⟨CoreExpr.launchKernel k' arg, Step.launchLeft hsk⟩

end EAccTT.CoreSoundness
