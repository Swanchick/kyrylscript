module Person (
    name: str,
    age: int,
    profession: str,
) {
    func new(name: str, age: int, profession: str) self {
        return self {
            name,
            age,
            profession,
        };
    };
};

func test(something: str) int {
    return 10;
}

println("Hello World");
