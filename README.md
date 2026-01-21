# 連結リストを実装して学ぶ Rust の所有権

このリポジトリは、[レバテックラボの記事「連結リストを実装して学ぶRustの所有権」](https://levtech.jp/media/article/column/detail_787/)の写経用プロジェクトです。

元リポジトリ: [yuk1ty/learn-ownership-with-linked-lists](https://github.com/yuk1ty/learn-ownership-with-linked-lists)

## 概要

連結リストの実装を通じて、Rust のメモリ管理と所有権システムを学びます。

## 学習内容

### 基礎編: 単方向連結リスト

- **スタックとヒープ**: メモリ領域を意識したプログラミング
- **Box**: ヒープ領域に値を割り当てるスマートポインタ
- **ムーブ**: 所有権の移動
- **ドロップ**: メモリの解放

### 発展編: 双方向連結リスト

- **Rc (Reference Counter)**: 複数の所有者を持てる参照カウント型
- **RefCell**: 内部可変性を提供するスマートポインタ
- **Rc<RefCell<T>>**: 複数所有 + 内部可変性の組み合わせ

### 読者への課題

- [ ] `unsafe` を使って `Rc<RefCell<T>>` を用いない双方向連結リストを実装する
- [ ] `GhostCell` で双方向連結リストを実装する
- [ ] その他さまざまな操作を実装してみる
- [ ] 簡単なアプリケーションを実装してみる

## 参考資料

- [連結リストを実装して学ぶRustの所有権 | レバテックラボ](https://levtech.jp/media/article/column/detail_787/)
- [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/intro.html)
- [『プログラミングRust』](https://www.oreilly.co.jp/books/9784873119786/)
- [『詳解Rustプログラミング』](https://www.shoeisha.co.jp/book/detail/9784798160221)
