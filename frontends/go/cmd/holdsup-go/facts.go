package main

import (
	"go/ast"
	"go/types"
)

// facts is what Go found out about the code of one function. Type parameters are already replaced by what they stand for,
// so nothing can ask what is true for all types that a parameter allows, such as which methods they have in common.
type facts struct {
	raw *types.Info // only for this file
	// These are about names. The types of what they name still have to go through typ or real.
	Uses, Defs map[*ast.Ident]types.Object
	Selections map[*ast.SelectorExpr]*types.Selection
	Instances  map[*ast.Ident]types.Instance
	targs      map[*types.TypeParam]types.Type
}

func newFacts(raw *types.Info, targs map[*types.TypeParam]types.Type) *facts {
	return &facts{raw, raw.Uses, raw.Defs, raw.Selections, raw.Instances, targs}
}

func (f *facts) ObjectOf(id *ast.Ident) types.Object { return f.raw.ObjectOf(id) }

func (f *facts) TypeOf(e ast.Expr) types.Type { return f.real(f.raw.TypeOf(e)) }

// About is what types.Info.Types has about an expression.
func (f *facts) About(e ast.Expr) types.TypeAndValue {
	tv := f.raw.Types[e]
	tv.Type = f.real(tv.Type)
	return tv
}

// generic says whether the code calls the type of an expression by a type parameter. Go then treats its length, and conversions to it, as not constant.
func (f *facts) generic(e ast.Expr) bool {
	_, ok := types.Unalias(f.raw.TypeOf(e)).(*types.TypeParam)
	return ok
}

// real gives the type that a type parameter stands for. Others stay as they are, even if type parameters are a part of them.
func (f *facts) real(t types.Type) types.Type {
	if t == nil {
		return nil
	}
	if p, ok := types.Unalias(t).(*types.TypeParam); ok && f.targs[p] != nil {
		return f.targs[p]
	}
	return t
}

// under says what a type is made of. Only this and methodless ask that.
func under(t types.Type) types.Type {
	known(t)
	return t.Underlying()
}

func known(t types.Type) {
	if _, ok := types.Unalias(t).(*types.TypeParam); ok {
		panic("the type parameter " + t.String() + " was not replaced")
	}
}
