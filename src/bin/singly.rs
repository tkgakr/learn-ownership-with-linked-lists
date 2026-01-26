struct List<T> {
    head: Link<T>,
}

// Boxを使って値をヒープに確保する
type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}

impl<T> List<T> {
    fn new() -> Self {
        List { head: None }
    }

    // 先頭に要素を追加する
    pub fn push(&mut self, elem: T) {
        // 新しいノードをヒープに確保する
        // Box::new でヒープにメモリを割り当て、ポインタをスタックに保持
        let new_node = Box::new(Node {
            elem,
            // self.head.take()で既存のheadを取り出し、新ノードのnextに設定
            // takeにより、self.headはいったんNoneになる
            next: self.head.take(),
        });
        // 新ノードをリストの先頭に設定
        self.head = Some(new_node);
    }

    // 先頭の要素を取り出す
    pub fn pop(&mut self) -> Option<T> {
        // self.headからノードを取り出す(takeで元の値はNoneになる)
        // map()でOption<T>の中身がある場合のみ処理を実行
        self.head.take().map(|node| {
            // 取り出したノードのnext をリストの新しいheadに設定
            // Boxの所有権が移動するため、旧headのメモリは自動的に解放される
            self.head = node.next;
            // ノードから要素を取り出して返す
            // node はここでスコープを抜けるが、next は既に所有権が移動済みなので安全
            node.elem
        })
    }

    // 先頭の要素を参照する（取り出さないので参照が返る)
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.elem)
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        // リストの先頭ノードを取り出す(self.headはNoneになる)
        let mut cur = self.head.take();

        // ノードが存在する限りループ
        while let Some(mut boxed_node) = cur {
            // 現在のノードのnextを取り出し cur に移動
            // これにより現在のノードへの参照がなくなり、自動的に解法される
            // take を使うことで、明示的にリンクを切断し、スタックオーバーフローを防ぐ
            cur = boxed_node.next.take();
            // boxed_node はここでスコープを抜け、nextが既に移動済みなので安全にドロップされる
        }
    }
}

fn main() {}
