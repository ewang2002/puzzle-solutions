type Pt = (f64, f64);

#[derive(Debug)]
#[allow(unused)]
pub struct Region {
    edges: Vec<Edge>,
}

impl Region {
    pub fn new(edges: Vec<Edge>) -> Self {
        Region { edges }
    }
}


#[derive(Copy, Clone, Debug)]
#[allow(unused)]
pub struct Edge {
    a: Pt,
    b: Pt,
}

impl Edge {
    pub fn new(a: Pt, b: Pt) -> Edge {
        Edge { a, b }
    }

    pub fn from_num<A1, A2, B1, B2>(a: (A1, A2), b: (B1, B2)) -> Edge
    where
        A1 : Into<f64>,
        A2 : Into<f64>,
        B1 : Into<f64>,
        B2 : Into<f64>,
    {
        let (a1, a2) = a;
        let (b1, b2) = b;
        Edge {
            a: (a1.into(), a2.into()),
            b: (b1.into(), b2.into()),
        }
    }
}

