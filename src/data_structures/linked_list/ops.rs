pub trait LinkedListOps<T> {
    // Informações
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;

    // Consulta
    fn get(&self, index: usize) -> Option<&T>;
    fn get_mut(&mut self, index: usize) -> Option<&mut T>;
    fn contains(&self, value: &T) -> bool
    where
        T: PartialEq;

    // Inserção
    fn push_front(&mut self, value: T);
    fn push_back(&mut self, value: T);

    // Remoção
    fn pop_front(&mut self) -> Option<T>;
    fn pop_back(&mut self) -> Option<T>;

    // Limpeza
    fn clear(&mut self);

    fn remove(&mut self, index: usize) -> Option<T>;
    fn insert(&mut self, index: usize, value: T);
}
