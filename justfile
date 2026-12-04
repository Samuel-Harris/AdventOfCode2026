set default-list := true
set positional-arguments

run day problem:
    rustc day_{{day}}/problem_{{problem}}/solution.rs -o day_{{day}}/problem_{{problem}}/solution
    cd day_{{day}}/problem_{{problem}} && ./solution
