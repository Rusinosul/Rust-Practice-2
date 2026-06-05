// Task 1
#[derive(Debug)]
struct Student {
    name: String,
    matriculation_number: u32,
    grade: Vec<f64>, // a list of grades
}

fn best(students: &Vec<Student>) -> &Student {
    let number_of_students = students.len();
    let mut best_student = &students[0];
    for i in 1..=number_of_students - 1 {
        if best_student.average() > students[i].average() {
            best_student = &students[i];
        }
    }
    return &best_student;
}

// Task 4
fn sort_students_by_grade(students: &mut Vec<Student>) {
    let number_of_students = students.len();
    if number_of_students < 2 {
        return;
    }

    for i in 0..number_of_students {
        for j in 0..number_of_students - 1 - i {
            let (left, right) = students.split_at_mut(j + 1);

            if left[j].average() > right[0].average() {
                std::mem::swap(&mut left[j], &mut right[0])
            }
        }
    }
}

impl Student {
    // Task 2
    fn average(&self) -> f64 {
        if self.grade.is_empty() {
            return 0.0;
        } else {
            let vector_size = self.grade.len();
            let mut sum = 0.0;
            let mut temp;
            let mut list_size = 0;

            for i in 0..=vector_size - 1 {
                temp = self.grade[i];
                sum += temp;
                list_size = list_size + 1;
            }
            let average = sum / list_size as f64;
            return average;
        }
    }

    // Task 3
    fn is_better_than(&self, other: &Student) -> bool {
        if self.average() < other.average() {
            return true;
        } else {
            return false;
        }
    }
}

fn print_students(students: &Vec<Student>) {
    let n = students.len();

    print!("[");

    for i in 0..n {
        if i == n - 1 {
            print!("{}", students[i].name);
        } else {
            print!("{}, ", students[i].name);
        }
    }

    print!("]");
}

fn main() {
    let student1 = Student {
        name: String::from("Rares"),
        matriculation_number: 123,
        grade: vec![1.0, 2.0, 1.9],
    };
    let student2 = Student {
        /*
         * If I don't change the name here the ownership of student1 goes over to
         * student2 because of the same String which can't be copied over since it's
         * not saved on the stack but on the heap
         */
        name: String::from("Tobi"),
        grade: vec![2.5, 3.0, 4.0],
        ..student1
    };
    // Task 2
    let average = student1.average();
    let student_name = &student1.name;

    println!("Average grade for {student_name} is: {average}");

    // Task 3
    let better = student1.is_better_than(&student2);
    let student_name2 = &student2.name;

    println!("{student_name} has better grades than {student_name2}? {better}");

    // Task 4
    let mut students = vec![student2, student1];
    let best_student = best(&students);
    let best_student_name = &best_student.name;

    println!("Best student of the students is {best_student_name}");

    sort_students_by_grade(&mut students);

    print_students(&students);
}
