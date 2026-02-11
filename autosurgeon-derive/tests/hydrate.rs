use std::{collections::HashMap, fmt::{Display, Formatter}};

use automerge::{transaction::Transactable, ObjType};
use autosurgeon::{Hydrate, HydrateError, Reconcile, hydrate, hydrate_prop};
use lexical::{NumberFormatBuilder, WriteFloatOptions};
use num_traits::Float;
use base64::Engine;

#[derive(Debug, Clone, Hydrate, Reconcile, PartialEq, Eq, Hash)]
pub struct OrderedProperty {
    pub value: VariantVal,
    pub order: i64,
}

impl OrderedProperty {
    pub fn new(value: VariantVal, order: i64) -> Self {
        Self { value, order }
    }
	pub fn get_value(&self) -> VariantVal {
		self.value.clone()
	}
}

impl Display for OrderedProperty{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.value.fmt(f)
    }
}

#[derive(Clone, Debug, Hydrate, Reconcile, PartialEq)]
pub enum RealT {
    F32(f32),
    F64(f64),
}

impl RealT {
    pub fn to_f32(&self) -> f32 {
        match self {
            RealT::F32(f) => *f,
            RealT::F64(f) => *f as f32,
        }
    }
    pub fn to_f64(&self) -> f64 {
        match self {
            RealT::F32(f) => *f as f64,
            RealT::F64(f) => *f,
        }
    }
}

impl From<f64> for RealT {
    fn from(f: f64) -> Self {
        RealT::F64(f)
    }
}

impl From<f32> for RealT {
    fn from(f: f32) -> Self {
        RealT::F32(f)
    }
}

#[derive(Clone, Debug, Hydrate, Reconcile)]
pub enum ElemType {
    Identifier(String),
    Resource(Option<String>, String),
    SubResource(String),
    ExtResource(String),
}



impl PartialEq for ElemType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ElemType::Identifier(a), ElemType::Identifier(b)) => a == b,
            (ElemType::Resource(a, b), ElemType::Resource(c, d)) => a == c && b == d,
            (ElemType::SubResource(a), ElemType::SubResource(b)) => a == b,
            (ElemType::ExtResource(a), ElemType::ExtResource(b)) => a == b,
            _ => false,
        }
    }
}

impl std::hash::Hash for ElemType {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            ElemType::Identifier(s) => s.hash(state),
            ElemType::Resource(a, b) => {
                if let Some(a) = a {
                    a.hash(state);
                }
                b.hash(state);
            }
            ElemType::SubResource(s) => s.hash(state),
            ElemType::ExtResource(a) => {
                a.hash(state);
            }
        }
    }
}


#[derive(Clone, Debug, Hydrate, Reconcile)]
pub enum VariantVal {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),

    Vector2(RealT, RealT),
    Vector2i(i32, i32),
    Rect2((RealT, RealT), (RealT, RealT)),
    Rect2i((i32, i32), (i32, i32)),
    Vector3(RealT, RealT, RealT),
    Vector3i(i32, i32, i32),
    Transform2d((RealT, RealT), (RealT, RealT), (RealT, RealT)),
    Vector4(RealT, RealT, RealT, RealT),
    Vector4i(i32, i32, i32, i32),
    Plane((RealT, RealT, RealT), RealT),
    Quaternion(RealT, RealT, RealT, RealT),
    Aabb((RealT, RealT, RealT), (RealT, RealT, RealT)),
    Basis((RealT, RealT, RealT), (RealT, RealT, RealT), (RealT, RealT, RealT)),
    Transform3d(
        ((RealT, RealT, RealT), (RealT, RealT, RealT), (RealT, RealT, RealT)),
        (RealT, RealT, RealT),
    ),
    Projection(
        (RealT, RealT, RealT, RealT),
        (RealT, RealT, RealT, RealT),
        (RealT, RealT, RealT, RealT),
        (RealT, RealT, RealT, RealT),
    ),
    Color(f32, f32, f32, f32),
    StringName(String),
    NodePath(String),
    Rid(String),
    Object(String, HashMap<String, OrderedProperty>),
    Callable,
    Signal,
    Dictionary(
        Option<(ElemType, ElemType)>,
        Vec<(OrderedProperty, OrderedProperty)>,
    ),
    Array(Option<ElemType>, Vec<OrderedProperty>),
    PackedByteArray(Vec<u8>),
    PackedInt32Array(Vec<i32>),
    PackedInt64Array(Vec<i64>),
    PackedFloat32Array(Vec<f32>),
    PackedFloat64Array(Vec<f64>),
    PackedStringArray(Vec<String>),
    PackedVector2Array(Vec<(RealT, RealT)>),
    PackedVector3Array(Vec<(RealT, RealT, RealT)>),
    PackedColorArray(Vec<(RealT, RealT, RealT, RealT)>),
    PackedVector4Array(Vec<(RealT, RealT, RealT, RealT)>),

    Resource(Option<String>, String),
    SubResource(String),
    ExtResource(String),
}

// IndexMap key support: Hash + Eq for Dictionary. Float uses to_bits() for stability.
impl PartialEq for VariantVal {
    fn eq(&self, other: &Self) -> bool {
        use VariantVal::*;
        match (self, other) {
            (Nil, Nil) => true,
            (Bool(a), Bool(b)) => a == b,
            (Int(a), Int(b)) => a == b,
            (Float(a), Float(b)) => a.to_bits() == b.to_bits(),
            (String(a), String(b)) => a == b,
            (Vector2(ax, ay), Vector2(bx, by)) => ax.to_f64().to_bits() == bx.to_f64().to_bits() && ay.to_f64().to_bits() == by.to_f64().to_bits(),
            (Vector2i(ax, ay), Vector2i(bx, by)) => (ax, ay) == (bx, by),
            (Rect2(ap, asz), Rect2(bp, bsz)) => {
                (ap.0.to_f64().to_bits(), ap.1.to_f64().to_bits(), asz.0.to_f64().to_bits(), asz.1.to_f64().to_bits())
                    == (bp.0.to_f64().to_bits(), bp.1.to_f64().to_bits(), bsz.0.to_f64().to_bits(), bsz.1.to_f64().to_bits())
            }
            (Rect2i(ap, asz), Rect2i(bp, bsz)) => (ap, asz) == (bp, bsz),
            (Vector3(ax, ay, az), Vector3(bx, by, bz)) => {
                [ax, ay, az].iter().zip([bx, by, bz].iter()).all(|(a, b)| a.to_f64().to_bits() == b.to_f64().to_bits())
            }
            (Vector3i(ax, ay, az), Vector3i(bx, by, bz)) => (ax, ay, az) == (bx, by, bz),
            (Transform2d(a0, a1, a2), Transform2d(b0, b1, b2)) => {
                (a0.0.to_f64().to_bits(), a0.1.to_f64().to_bits(), a1.0.to_f64().to_bits(), a1.1.to_f64().to_bits(), a2.0.to_f64().to_bits(), a2.1.to_f64().to_bits())
                    == (b0.0.to_f64().to_bits(), b0.1.to_f64().to_bits(), b1.0.to_f64().to_bits(), b1.1.to_f64().to_bits(), b2.0.to_f64().to_bits(), b2.1.to_f64().to_bits())
            }
            (Vector4(ax, ay, az, aw), Vector4(bx, by, bz, bw)) => {
                [ax, ay, az, aw].iter().zip([bx, by, bz, bw].iter()).all(|(a, b)| a.to_f64().to_bits() == b.to_f64().to_bits())
            }
            (Vector4i(ax, ay, az, aw), Vector4i(bx, by, bz, bw)) => (ax, ay, az, aw) == (bx, by, bz, bw),
            (Plane(an, ad), Plane(bn, bd)) => {
                (an.0.to_f64().to_bits(), an.1.to_f64().to_bits(), an.2.to_f64().to_bits(), ad.to_f64().to_bits())
                    == (bn.0.to_f64().to_bits(), bn.1.to_f64().to_bits(), bn.2.to_f64().to_bits(), bd.to_f64().to_bits())
            }
            (Quaternion(ax, ay, az, aw), Quaternion(bx, by, bz, bw)) => {
                [ax, ay, az, aw].iter().zip([bx, by, bz, bw].iter()).all(|(a, b)| a.to_f64().to_bits() == b.to_f64().to_bits())
            }
            (Aabb(ap, asz), Aabb(bp, bsz)) => {
                (ap.0.to_f64().to_bits(), ap.1.to_f64().to_bits(), ap.2.to_f64().to_bits(), asz.0.to_f64().to_bits(), asz.1.to_f64().to_bits(), asz.2.to_f64().to_bits())
                    == (bp.0.to_f64().to_bits(), bp.1.to_f64().to_bits(), bp.2.to_f64().to_bits(), bsz.0.to_f64().to_bits(), bsz.1.to_f64().to_bits(), bsz.2.to_f64().to_bits())
            }
            (Basis(a0, a1, a2), Basis(b0, b1, b2)) => {
                let abits = (a0.0.to_f64().to_bits(), a0.1.to_f64().to_bits(), a0.2.to_f64().to_bits(), a1.0.to_f64().to_bits(), a1.1.to_f64().to_bits(), a1.2.to_f64().to_bits(), a2.0.to_f64().to_bits(), a2.1.to_f64().to_bits(), a2.2.to_f64().to_bits());
                let bbits = (b0.0.to_f64().to_bits(), b0.1.to_f64().to_bits(), b0.2.to_f64().to_bits(), b1.0.to_f64().to_bits(), b1.1.to_f64().to_bits(), b1.2.to_f64().to_bits(), b2.0.to_f64().to_bits(), b2.1.to_f64().to_bits(), b2.2.to_f64().to_bits());
                abits == bbits
            }
            (Transform3d(ab, ao), Transform3d(bb, bo)) => {
                let (a0, a1, a2) = ab;
                let (b0, b1, b2) = bb;
                let abits = (a0.0.to_f64().to_bits(), a0.1.to_f64().to_bits(), a0.2.to_f64().to_bits(), a1.0.to_f64().to_bits(), a1.1.to_f64().to_bits(), a1.2.to_f64().to_bits(), a2.0.to_f64().to_bits(), a2.1.to_f64().to_bits(), a2.2.to_f64().to_bits(), ao.0.to_f64().to_bits(), ao.1.to_f64().to_bits(), ao.2.to_f64().to_bits());
                let bbits = (b0.0.to_f64().to_bits(), b0.1.to_f64().to_bits(), b0.2.to_f64().to_bits(), b1.0.to_f64().to_bits(), b1.1.to_f64().to_bits(), b1.2.to_f64().to_bits(), b2.0.to_f64().to_bits(), b2.1.to_f64().to_bits(), b2.2.to_f64().to_bits(), bo.0.to_f64().to_bits(), bo.1.to_f64().to_bits(), bo.2.to_f64().to_bits());
                abits == bbits
            }
            (Projection(a0, a1, a2, a3), Projection(b0, b1, b2, b3)) => {
                let abits = [
                    a0.0.to_f64().to_bits(), a0.1.to_f64().to_bits(), a0.2.to_f64().to_bits(), a0.3.to_f64().to_bits(),
                    a1.0.to_f64().to_bits(), a1.1.to_f64().to_bits(), a1.2.to_f64().to_bits(), a1.3.to_f64().to_bits(),
                    a2.0.to_f64().to_bits(), a2.1.to_f64().to_bits(), a2.2.to_f64().to_bits(), a2.3.to_f64().to_bits(),
                    a3.0.to_f64().to_bits(), a3.1.to_f64().to_bits(), a3.2.to_f64().to_bits(), a3.3.to_f64().to_bits(),
                ];
                let bbits = [
                    b0.0.to_f64().to_bits(), b0.1.to_f64().to_bits(), b0.2.to_f64().to_bits(), b0.3.to_f64().to_bits(),
                    b1.0.to_f64().to_bits(), b1.1.to_f64().to_bits(), b1.2.to_f64().to_bits(), b1.3.to_f64().to_bits(),
                    b2.0.to_f64().to_bits(), b2.1.to_f64().to_bits(), b2.2.to_f64().to_bits(), b2.3.to_f64().to_bits(),
                    b3.0.to_f64().to_bits(), b3.1.to_f64().to_bits(), b3.2.to_f64().to_bits(), b3.3.to_f64().to_bits(),
                ];
                abits.iter().zip(bbits.iter()).all(|(a, b)| a == b)
            }
            (Color(ar, ag, ab, aa), Color(br, bg, bb, ba)) => {
                [*ar, *ag, *ab, *aa].iter().zip([*br, *bg, *bb, *ba].iter()).all(|(x, y)| x.to_bits() == y.to_bits())
            }
            (StringName(a), StringName(b)) => a == b,
            (NodePath(a), NodePath(b)) => a == b,
            (Rid(a), Rid(b)) => a == b,
            (Object(ta, pa), Object(tb, pb)) => ta == tb && pa == pb,
            (Callable, Callable) | (Signal, Signal) => true,
            (Dictionary(type_a, ma), Dictionary(type_b, mb)) => type_a == type_b && ma == mb,
            (Array(type_a, aa), Array(type_b, ab)) => type_a == type_b && aa == ab,
            (PackedByteArray(a), PackedByteArray(b)) => a == b,
            (PackedInt32Array(a), PackedInt32Array(b)) => a == b,
            (PackedInt64Array(a), PackedInt64Array(b)) => a == b,
            (PackedFloat32Array(a), PackedFloat32Array(b)) => a.iter().zip(b.iter()).all(|(x, y)| x.to_bits() == y.to_bits()),
            (PackedFloat64Array(a), PackedFloat64Array(b)) => a.iter().zip(b.iter()).all(|(x, y)| x.to_bits() == y.to_bits()),
            (PackedStringArray(a), PackedStringArray(b)) => a == b,
            (PackedVector2Array(a), PackedVector2Array(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(p, q)| p.0.to_f64().to_bits() == q.0.to_f64().to_bits() && p.1.to_f64().to_bits() == q.1.to_f64().to_bits()),
            (PackedVector3Array(a), PackedVector3Array(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(p, q)| {
                [p.0.to_f64(), p.1.to_f64(), p.2.to_f64()].iter().zip([q.0.to_f64(), q.1.to_f64(), q.2.to_f64()].iter()).all(|(x, y)| x.to_bits() == y.to_bits())
            }),
            (PackedVector4Array(a), PackedVector4Array(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(p, q)| {
                [p.0.to_f64(), p.1.to_f64(), p.2.to_f64(), p.3.to_f64()].iter().zip([q.0.to_f64(), q.1.to_f64(), q.2.to_f64(), q.3.to_f64()].iter()).all(|(x, y)| x.to_bits() == y.to_bits())
            }),
            (PackedColorArray(a), PackedColorArray(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(p, q)| {
                [p.0.to_f64(), p.1.to_f64(), p.2.to_f64(), p.3.to_f64()].iter().zip([q.0.to_f64(), q.1.to_f64(), q.2.to_f64(), q.3.to_f64()].iter()).all(|(x, y)| x.to_bits() == y.to_bits())
            }),
            (Resource(ua, pa), Resource(ub, pb)) => (ua, pa) == (ub, pb),
            (SubResource(a), SubResource(b)) => a == b,
            (ExtResource(ia), ExtResource(ib)) => ia == ib,
            _ => false,
        }
    }
}

impl Eq for VariantVal {}

impl std::hash::Hash for VariantVal {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            VariantVal::Nil => {}
            VariantVal::Bool(b) => b.hash(state),
            VariantVal::Int(i) => i.hash(state),
            VariantVal::Float(f) => f.to_bits().hash(state),
            VariantVal::String(s) => s.hash(state),
            VariantVal::Vector2(x, y) => {
                x.to_f64().to_bits().hash(state);
                y.to_f64().to_bits().hash(state);
            }
            VariantVal::Vector2i(x, y) => (x, y).hash(state),
            VariantVal::Rect2((x0, y0), (x1, y1)) => {
                (x0.to_f64().to_bits(), y0.to_f64().to_bits(), x1.to_f64().to_bits(), y1.to_f64().to_bits()).hash(state);
            }
            VariantVal::Rect2i(a, b) => (a, b).hash(state),
            VariantVal::Vector3(x, y, z) => (x.to_f64().to_bits(), y.to_f64().to_bits(), z.to_f64().to_bits()).hash(state),
            VariantVal::Vector3i(x, y, z) => (x, y, z).hash(state),
            VariantVal::StringName(s) => s.hash(state),
            VariantVal::NodePath(s) => s.hash(state),
            VariantVal::Rid(s) => s.hash(state),
            VariantVal::Object(t, props) => {
                t.hash(state);
                for (k, v) in props {
                    k.hash(state);
                    v.hash(state);
                }
            }
            VariantVal::Callable | VariantVal::Signal => {}
            VariantVal::Dictionary(_, map) => {
                for (k, v) in map {
                    k.hash(state);
                    v.hash(state);
                }
            }
            VariantVal::Array(_, arr) => {
                for v in arr {
                    v.hash(state);
                }
            }
            VariantVal::PackedByteArray(b) => b.hash(state),
            VariantVal::PackedInt32Array(a) => a.hash(state),
            VariantVal::PackedInt64Array(a) => a.hash(state),
            VariantVal::PackedFloat32Array(a) => a.iter().for_each(|f| f.to_bits().hash(state)),
            VariantVal::PackedFloat64Array(a) => a.iter().for_each(|f| f.to_bits().hash(state)),
            VariantVal::PackedStringArray(a) => a.hash(state),
            VariantVal::PackedVector2Array(a) => a.iter().for_each(|(x, y)| {
                x.to_f64().to_bits().hash(state);
                y.to_f64().to_bits().hash(state);
            }),
            VariantVal::PackedVector3Array(a) => a.iter().for_each(|(x, y, z)| {
                x.to_f64().to_bits().hash(state);
                y.to_f64().to_bits().hash(state);
                z.to_f64().to_bits().hash(state);
            }),
            VariantVal::PackedVector4Array(a) => a.iter().for_each(|(x, y, z, w)| {
                x.to_f64().to_bits().hash(state);
                y.to_f64().to_bits().hash(state);
                z.to_f64().to_bits().hash(state);
                w.to_f64().to_bits().hash(state);
            }),
            VariantVal::PackedColorArray(a) => a.iter().for_each(|(r, g, b, a)| {
                r.to_f64().to_bits().hash(state);
                g.to_f64().to_bits().hash(state);
                b.to_f64().to_bits().hash(state);
                a.to_f64().to_bits().hash(state);
            }),
            VariantVal::Resource(u, p) => (u, p).hash(state),
            VariantVal::SubResource(s) => s.hash(state),
            VariantVal::ExtResource(id) => id.hash(state),
            VariantVal::Transform2d(a0, a1, a2) => {
                (a0.0.to_f64().to_bits(), a0.1.to_f64().to_bits(), a1.0.to_f64().to_bits(), a1.1.to_f64().to_bits(), a2.0.to_f64().to_bits(), a2.1.to_f64().to_bits()).hash(state);
            }
            VariantVal::Vector4(x, y, z, w) => (x.to_f64().to_bits(), y.to_f64().to_bits(), z.to_f64().to_bits(), w.to_f64().to_bits()).hash(state),
            VariantVal::Vector4i(x, y, z, w) => (x, y, z, w).hash(state),
            VariantVal::Plane(n, d) => (n.0.to_f64().to_bits(), n.1.to_f64().to_bits(), n.2.to_f64().to_bits(), d.to_f64().to_bits()).hash(state),
            VariantVal::Quaternion(x, y, z, w) => (x.to_f64().to_bits(), y.to_f64().to_bits(), z.to_f64().to_bits(), w.to_f64().to_bits()).hash(state),
            VariantVal::Aabb(p, s) => (p.0.to_f64().to_bits(), p.1.to_f64().to_bits(), p.2.to_f64().to_bits(), s.0.to_f64().to_bits(), s.1.to_f64().to_bits(), s.2.to_f64().to_bits()).hash(state),
            VariantVal::Basis(a0, a1, a2) => {
                (a0.0.to_f64().to_bits(), a0.1.to_f64().to_bits(), a0.2.to_f64().to_bits(), a1.0.to_f64().to_bits(), a1.1.to_f64().to_bits(), a1.2.to_f64().to_bits(), a2.0.to_f64().to_bits(), a2.1.to_f64().to_bits(), a2.2.to_f64().to_bits()).hash(state);
            }
            VariantVal::Transform3d(b, o) => {
                let (b0, b1, b2) = b;
                (b0.0.to_f64().to_bits(), b0.1.to_f64().to_bits(), b0.2.to_f64().to_bits(), b1.0.to_f64().to_bits(), b1.1.to_f64().to_bits(), b1.2.to_f64().to_bits(), b2.0.to_f64().to_bits(), b2.1.to_f64().to_bits(), b2.2.to_f64().to_bits(), o.0.to_f64().to_bits(), o.1.to_f64().to_bits(), o.2.to_f64().to_bits()).hash(state);
            }
            VariantVal::Projection(a0, a1, a2, a3) => {
                // flatten all fields to bits and hash in order, since tuples of 16 u64 do not implement Hash
                let fields = [
                    a0.0.to_f64().to_bits(), a0.1.to_f64().to_bits(), a0.2.to_f64().to_bits(), a0.3.to_f64().to_bits(),
                    a1.0.to_f64().to_bits(), a1.1.to_f64().to_bits(), a1.2.to_f64().to_bits(), a1.3.to_f64().to_bits(),
                    a2.0.to_f64().to_bits(), a2.1.to_f64().to_bits(), a2.2.to_f64().to_bits(), a2.3.to_f64().to_bits(),
                    a3.0.to_f64().to_bits(), a3.1.to_f64().to_bits(), a3.2.to_f64().to_bits(), a3.3.to_f64().to_bits(),
                ];
                for f in fields {
                    f.hash(state);
                }
            }
            VariantVal::Color(r, g, b, a) => (r.to_bits(), g.to_bits(), b.to_bits(), a.to_bits()).hash(state),
        }
    }
}

// -----------------------------------------------------------------------------
// Float formatting (Godot rtos_fix / num_scientific via lexical Grisu2)
// -----------------------------------------------------------------------------

const LEXICAL_FORMAT: u128 = NumberFormatBuilder::new()
    .required_exponent_sign(true)
    .build_strict();

/// Trait to call lexical's formatter with the correct type (f32 vs f64). Rust cannot
/// compare generic `T` to a type like `f32`, so we dispatch via this trait instead.
trait FormatFloatLexical {
    fn format_float_lexical(self, options: &WriteFloatOptions) -> String;
}
impl FormatFloatLexical for f32 {
    fn format_float_lexical(self, options: &WriteFloatOptions) -> String {
        lexical::to_string_with_options::<f32, LEXICAL_FORMAT>(self, options)
    }
}
impl FormatFloatLexical for f64 {
    fn format_float_lexical(self, options: &WriteFloatOptions) -> String {
        lexical::to_string_with_options::<f64, LEXICAL_FORMAT>(self, options)
    }
}

/// Formats a float for variant text output. Matches Godot's rtos_fix/num_scientific:
/// 0 → "0", nan → "nan", inf → "inf", -inf → "-inf", finite → Grisu2 short decimal.
pub fn format_float_for_variant<T: Float + FormatFloatLexical>(value: T) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() { "-inf" } else { "inf" }.to_string();
    }
    let options = WriteFloatOptions::builder()
        .trim_floats(true)
        .build()
        .unwrap();
    value.format_float_lexical(&options)
}

/// Float for variant output: use format_float_for_variant then append ".0" if result looks like an integer (Godot rule).
fn rtos_fix_impl<T: Float + FormatFloatLexical>(value: T, compat: bool) -> String {
    if value.is_zero() {
        return "0".to_string();
    }
    if compat && value.is_infinite() && value.is_sign_negative() {
        return "inf_neg".to_string();
    }
    format_float_for_variant(value)
}
trait RTosFix {
    fn rtos_fix(&self, compat: bool) -> String;
}

impl RTosFix for f32 {
    fn rtos_fix(&self, compat: bool) -> String {
        rtos_fix_impl(*self, compat)
    }
}

impl RTosFix for f64 {
    fn rtos_fix(&self, compat: bool) -> String {
        rtos_fix_impl(*self, compat)
    }
}

impl Display for ElemType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ElemType::Identifier(s) => write!(f, "{}", s),
            ElemType::Resource(uid, path) => match uid {
                Some(uid) => write!(f, "Resource(\"{}\", \"{}\")", uid, path),
                None => write!(f, "Resource(\"{}\")", path),
            },
            ElemType::SubResource(s) => write!(f, "SubResource(\"{}\")", s),
            ElemType::ExtResource(id) => write!(f, "ExtResource(\"{}\")", id),
        }
    }
}

impl VariantVal {
    pub fn to_string_compat(&self, compat: bool) -> Result<String, std::fmt::Error> {
        let mut output = String::new();
        self.value_to_string_write(&mut output, compat)?;
        Ok(output)
    }

    fn value_to_string_write(&self, f: &mut dyn std::fmt::Write, compat: bool) -> std::fmt::Result {
        use VariantVal::*;

        match self {
            Nil => write!(f, "null"),
            Bool(b) => write!(f, "{}", if *b { "true" } else { "false" }),
            Int(i) => write!(f, "{}", i),
            Float(x) => write!(f, "{}", {
                let s = rtos_fix_impl(*x, compat);
                if s == "inf" || s == "-inf" || s == "nan" || s == "inf_neg" || s.contains('.') || s.contains('e') || s.contains('E') {
                    s
                } else {
                    format!("{}.0", s)
                }
            }),
            String(s) => write!(f, "\"{}\"", escape_string_for_variant(s)),
            Vector2(x, y) => write!(f, "Vector2({}, {})", x.rtos_fix(compat), y.rtos_fix(compat)),
            Vector2i(x, y) => write!(f, "Vector2i({}, {})", x, y),
            Rect2(p, sz) => write!(f, "Rect2({}, {}, {}, {})", p.0.rtos_fix(compat), p.1.rtos_fix(compat), sz.0.rtos_fix(compat), sz.1.rtos_fix(compat)),
            Rect2i((px, py), (sx, sy)) => write!(f, "Rect2i({}, {}, {}, {})", px, py, sx, sy),
            Vector3(x, y, z) => write!(f, "Vector3({}, {}, {})", x.rtos_fix(compat), y.rtos_fix(compat), z.rtos_fix(compat)),
            Vector3i(x, y, z) => write!(f, "Vector3i({}, {}, {})", x, y, z),
            Transform2d(c0, c1, c2) => write!(f, "Transform2D({}, {}, {}, {}, {}, {})", c0.0.rtos_fix(compat), c0.1.rtos_fix(compat), c1.0.rtos_fix(compat), c1.1.rtos_fix(compat), c2.0.rtos_fix(compat), c2.1.rtos_fix(compat)),
            Vector4(x, y, z, w) => write!(f, "Vector4({}, {}, {}, {})", x.rtos_fix(compat), y.rtos_fix(compat), z.rtos_fix(compat), w.rtos_fix(compat)),
            Vector4i(x, y, z, w) => write!(f, "Vector4i({}, {}, {}, {})", x, y, z, w),
            Plane((nx, ny, nz), d) => write!(f, "Plane({}, {}, {}, {})", nx.rtos_fix(compat), ny.rtos_fix(compat), nz.rtos_fix(compat), d.rtos_fix(compat)),
            Quaternion(x, y, z, w) => write!(f, "Quaternion({}, {}, {}, {})", x.rtos_fix(compat), y.rtos_fix(compat), z.rtos_fix(compat), w.rtos_fix(compat)),
            Aabb(p, s) => write!(f, "AABB({}, {}, {}, {}, {}, {})", p.0.rtos_fix(compat), p.1.rtos_fix(compat), p.2.rtos_fix(compat), s.0.rtos_fix(compat), s.1.rtos_fix(compat), s.2.rtos_fix(compat)),
            Basis(r0, r1, r2) => write!(f, "Basis({}, {}, {}, {}, {}, {}, {}, {}, {})", r0.0.rtos_fix(compat), r0.1.rtos_fix(compat), r0.2.rtos_fix(compat), r1.0.rtos_fix(compat), r1.1.rtos_fix(compat), r1.2.rtos_fix(compat), r2.0.rtos_fix(compat), r2.1.rtos_fix(compat), r2.2.rtos_fix(compat)),
            Transform3d((r0, r1, r2), o) => write!(f, "Transform3D({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})", r0.0.rtos_fix(compat), r0.1.rtos_fix(compat), r0.2.rtos_fix(compat), r1.0.rtos_fix(compat), r1.1.rtos_fix(compat), r1.2.rtos_fix(compat), r2.0.rtos_fix(compat), r2.1.rtos_fix(compat), r2.2.rtos_fix(compat), o.0.rtos_fix(compat), o.1.rtos_fix(compat), o.2.rtos_fix(compat)),
            Projection(c0, c1, c2, c3) => write!(f, "Projection({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})", c0.0.rtos_fix(compat), c0.1.rtos_fix(compat), c0.2.rtos_fix(compat), c0.3.rtos_fix(compat), c1.0.rtos_fix(compat), c1.1.rtos_fix(compat), c1.2.rtos_fix(compat), c1.3.rtos_fix(compat), c2.0.rtos_fix(compat), c2.1.rtos_fix(compat), c2.2.rtos_fix(compat), c2.3.rtos_fix(compat), c3.0.rtos_fix(compat), c3.1.rtos_fix(compat), c3.2.rtos_fix(compat), c3.3.rtos_fix(compat)),
            Color(r, g, b, a) => write!(f, "Color({}, {}, {}, {})", rtos_fix_impl(*r, compat), rtos_fix_impl(*g, compat), rtos_fix_impl(*b, compat), rtos_fix_impl(*a, compat)),
            StringName(s) => write!(f, "&\"{}\"", escape_string_for_variant(s)),
            NodePath(s) => write!(f, "NodePath(\"{}\")", escape_string_for_variant(s)),
            Rid(id) => if id.is_empty() { write!(f, "RID()") } else { write!(f, "RID({})", id) },
            Object(ty, props) => {
                write!(f, "Object({}, ", ty)?;
                let mut first = true;
                for (k, v) in props {
                    if !first {
                        write!(f, ", ")?;
                    }
                    first = false;
                    write!(f, "\"{}\": ", escape_string_for_variant(k))?;
                    v.value.value_to_string_write(f, compat)?;
                }
                write!(f, ")")
            }
            Callable => write!(f, "Callable()"),
            Signal => write!(f, "Signal()"),
            Dictionary(typed, pairs) => {
                if let Some((key_type, value_type)) = typed {
                    write!(f, "Dictionary[{}, {}](", key_type, value_type)?;
                }
                write!(f, "{{")?;
                let size = pairs.len();
                if size > 0 {
                    write!(f, "\n")?;
                }
                for (i, (key, value)) in pairs.iter().enumerate() {
                    key.value.value_to_string_write(f, compat)?;
                    write!(f, ": ")?;
                    value.value.value_to_string_write(f, compat)?;
                    if i < size - 1 {
                        write!(f, ",")?;
                    }
                    write!(f, "\n")?;
                }
                write!(f, "}}")?;
                if typed.is_some() {
                    write!(f, ")")?;
                }
                Ok(())
            }
            Array(elem_type, arr) => {
                if let Some(et) = elem_type {
                    write!(f, "Array[{}](", et)?;
                }
                write!(f, "[")?;
                for (i, v) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    v.value.value_to_string_write(f, compat)?;
                }
                write!(f, "]")?;
                if elem_type.is_some() {
                    write!(f, ")")?;
                }
                Ok(())
            }
            PackedByteArray(bytes) => {
                write!(f, "PackedByteArray(")?;
                if bytes.is_empty() {
                    write!(f, ")")?;
                } else if compat {
                    // write the bytes as a list of numbers
                    for (i, b) in bytes.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{}", b)?;
                    }
                } else {
                    write!(f, "\"{}\")", base64::engine::general_purpose::STANDARD.encode(bytes))?;
                }
                Ok(())
            }
            PackedInt32Array(arr) => {
                write!(f, "PackedInt32Array(")?;
                for (i, x) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", x)?;
                }
                write!(f, ")")
            }
            PackedInt64Array(arr) => {
                write!(f, "PackedInt64Array(")?;
                for (i, x) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", x)?;
                }
                write!(f, ")")
            }
            PackedFloat32Array(arr) => {
                write!(f, "PackedFloat32Array(")?;
                for (i, x) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", x.rtos_fix(compat))?;
                }
                write!(f, ")")
            }
            PackedFloat64Array(arr) => {
                write!(f, "PackedFloat64Array(")?;
                for (i, x) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", x.rtos_fix(compat))?;
                }
                write!(f, ")")
            }
            PackedStringArray(arr) => {
                write!(f, "PackedStringArray(")?;
                for (i, s) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "\"{}\"", escape_string_for_variant(s))?;
                }
                write!(f, ")")
            }
            PackedVector2Array(arr) => {
                write!(f, "PackedVector2Array(")?;
                for (i, (x, y)) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}, {}", x.rtos_fix(compat), y.rtos_fix(compat))?;
                }
                write!(f, ")")
            }
            PackedVector3Array(arr) => {
                write!(f, "PackedVector3Array(")?;
                for (i, (x, y, z)) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}, {}, {}", x.rtos_fix(compat), y.rtos_fix(compat), z.rtos_fix(compat))?;
                }
                write!(f, ")")
            }
            PackedVector4Array(arr) => {
                write!(f, "PackedVector4Array(")?;
                for (i, (x, y, z, w)) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}, {}, {}, {}", x.rtos_fix(compat), y.rtos_fix(compat), z.rtos_fix(compat), w.rtos_fix(compat))?;
                }
                write!(f, ")")
            }
            PackedColorArray(arr) => {
                write!(f, "PackedColorArray(")?;
                for (i, (r, g, b, a)) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}, {}, {}, {}", r.rtos_fix(compat), g.rtos_fix(compat), b.rtos_fix(compat), a.rtos_fix(compat))?;
                }
                write!(f, ")")
            }
            Resource(uid_opt, path) => {
                if let Some(uid) = uid_opt {
                    write!(f, "Resource(\"{}\", \"{}\")", escape_string_for_variant(uid), escape_string_for_variant(path))
                } else {
                    write!(f, "Resource(\"{}\")", escape_string_for_variant(path))
                }
            }
            SubResource(id) => write!(f, "SubResource(\"{}\")", escape_string_for_variant(id)),
            ExtResource(id) => {
                write!(f, "ExtResource(\"{}\")", escape_string_for_variant(id))
            }
        }
        }
}

impl Display for VariantVal {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.value_to_string_write(f, true)
    }
}



// -----------------------------------------------------------------------------
// RealT (f32/f64 for Godot real_t)
// -----------------------------------------------------------------------------


impl RTosFix for RealT {
    fn rtos_fix(&self, compat: bool) -> String {
        match self {
            RealT::F32(f) => rtos_fix_impl(*f, compat),
            RealT::F64(f) => rtos_fix_impl(*f, compat),
        }
    }
}


/// Escape string for variant text (multiline style: only \ and ").
fn escape_string_for_variant(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out
}

#[derive(Debug, Hydrate, PartialEq)]
struct Company {
    employees: Vec<Employee>,
    name: String,
}

#[derive(Debug, Hydrate, PartialEq)]
struct Employee {
    name: String,
    number: u64,
}

#[test]
fn hydrate_struct() {
    let mut doc = automerge::AutoCommit::new();
    let microsoft = doc
        .put_object(automerge::ROOT, "microsoft", ObjType::Map)
        .unwrap();
    doc.put(&microsoft, "name", "Microsoft").unwrap();
    let emps = doc
        .put_object(&microsoft, "employees", ObjType::List)
        .unwrap();
    let satya = doc.insert_object(&emps, 0, ObjType::Map).unwrap();
    doc.put(&satya, "name", "Satya Nadella").unwrap();
    doc.put(&satya, "number", 1_u64).unwrap();

    let result: Company = hydrate_prop(&doc, &automerge::ROOT, "microsoft").unwrap();
    assert_eq!(
        result,
        Company {
            name: "Microsoft".to_string(),
            employees: vec![Employee {
                name: "Satya Nadella".to_string(),
                number: 1_u64,
            }]
        }
    );
}

#[derive(Debug, Hydrate, PartialEq)]
struct SpecialString(String);

#[test]
fn hydrate_newtype_struct() {
    let mut doc = automerge::AutoCommit::new();
    doc.put(&automerge::ROOT, "key", "value").unwrap();
    let result: SpecialString = hydrate_prop(&doc, &automerge::ROOT, "key").unwrap();
    assert_eq!(result, SpecialString("value".to_string()));
}

// Just here to check that generics are propagated correctly
#[derive(Hydrate)]
#[allow(dead_code)]
struct Wrapped<T>(T);

#[derive(Debug, Hydrate, PartialEq)]
struct LatLng(f64, f64);

#[test]
fn hydrate_tuple_struct() {
    let mut doc = automerge::AutoCommit::new();
    let coord = doc
        .put_object(&automerge::ROOT, "coord", ObjType::List)
        .unwrap();
    doc.insert(&coord, 0, 1.2).unwrap();
    doc.insert(&coord, 1, 2.3).unwrap();
    let coordinate: LatLng = hydrate_prop(&doc, &automerge::ROOT, "coord").unwrap();
    assert_eq!(coordinate, LatLng(1.2, 2.3));
}

#[derive(Debug, Hydrate, PartialEq)]
enum Color {
    Red,
    Green,
}

#[test]
fn hydrate_unit_enum() {
    let mut doc = automerge::AutoCommit::new();
    doc.put(&automerge::ROOT, "color", "Red").unwrap();
    let red: Color = hydrate_prop(&doc, &automerge::ROOT, "color").unwrap();
    assert_eq!(red, Color::Red);
}

#[derive(Debug, Hydrate, PartialEq)]
enum Coordinate {
    LatLng { lat: f64, lng: f64 },
}

#[test]
fn hydrate_named_field_enum() {
    let mut doc = automerge::AutoCommit::new();
    let latlng = doc
        .put_object(&automerge::ROOT, "LatLng", ObjType::Map)
        .unwrap();
    doc.put(&latlng, "lat", 1.2).unwrap();
    doc.put(&latlng, "lng", 2.3).unwrap();
    let coordinate: Coordinate = hydrate(&doc).unwrap();
    assert_eq!(coordinate, Coordinate::LatLng { lat: 1.2, lng: 2.3 });
}

#[derive(Debug, Hydrate, PartialEq)]
enum ValueHolder {
    Int(u32),
}

#[test]
fn hydrate_single_value_tuple_enum_variant() {
    let mut doc = automerge::AutoCommit::new();
    doc.put(&automerge::ROOT, "Int", 234_u64).unwrap();
    let holder: ValueHolder = hydrate(&doc).unwrap();
    assert_eq!(holder, ValueHolder::Int(234));
}

#[derive(Debug, Hydrate, PartialEq)]
enum Vector {
    ThreeD(f64, f64, f64),
}

#[test]
fn hydrate_multi_value_tuple_enum_variant() {
    let mut doc = automerge::AutoCommit::new();
    let three = doc
        .put_object(&automerge::ROOT, "ThreeD", ObjType::List)
        .unwrap();
    doc.insert(&three, 0, 1.2).unwrap();
    doc.insert(&three, 1, 3.4).unwrap();
    doc.insert(&three, 2, 5.6).unwrap();
    let vec: Vector = hydrate(&doc).unwrap();
    assert_eq!(vec, Vector::ThreeD(1.2, 3.4, 5.6));
}


fn make_variant_val(i: usize) -> VariantVal {
    VariantVal::Basis((RealT::F64(i as f64), RealT::F64(i as f64), RealT::F64(i as f64)), (RealT::F64(i as f64), RealT::F64(i as f64), RealT::F64(i as f64)), (RealT::F64(i as f64), RealT::F64(i as f64), RealT::F64(i as f64)))
    // .to_string()/
}

fn make_variant_val_string(i: usize) -> String {
    make_variant_val(i).to_string()
}


#[test]
fn hydrate_performance(){
    const TEST_SIZE: usize = 100;

    let _string_time_taken = { 
        let mut doc = automerge::AutoCommit::new();
        let mut hashmap: HashMap<String, VariantVal> = HashMap::new();
        for i in 0..TEST_SIZE {
            // use reconcile to put the variant val into the map
            hashmap.insert(i.to_string(), make_variant_val(i));
        }
        autosurgeon::reconcile::reconcile_prop(&mut doc, automerge::ROOT, "map", hashmap).unwrap();

        let start = std::time::Instant::now();
        let result: Result<HashMap<String, VariantVal>,HydrateError> = crate::hydrate::hydrate_prop(&doc, automerge::ROOT, "map");
        assert!(result.is_ok());
        let hydrated = result.unwrap();
        let end = std::time::Instant::now();
        println!("Time taken when hydrating HashMap<String, VariantVal>: {:?}", end - start);
        end - start
    };
    let _string_time_taken = {
        let mut doc = automerge::AutoCommit::new();
        let mut hashmap: HashMap<String, String> = HashMap::new();
        for i in 0..TEST_SIZE {
            hashmap.insert(i.to_string(), make_variant_val_string(i));
        }
        autosurgeon::reconcile::reconcile_prop(&mut doc, automerge::ROOT, "map", hashmap).unwrap();
        let start = std::time::Instant::now();
        let result: Result<HashMap<String, String>,HydrateError> = crate::hydrate::hydrate_prop(&doc, automerge::ROOT, "map");
        assert!(result.is_ok());
        let hydrated = result.unwrap();
        let end = std::time::Instant::now();
        println!("Time taken when hydrating HashMap<String, VariantVal as String> {:?}", end - start);
        end - start
    };
}