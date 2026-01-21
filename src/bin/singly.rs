struct List<T> {
    head: Link<T>,
}

type Link<T> = Option<Node<T>>;

struct Node<T> {
    elem: T,
    next: Box<Link<T>>,
}
fn main() {}
