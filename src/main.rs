
mod obj{
    use std::collections::{HashMap};
    pub fn obj_alumno() -> HashMap<String, f64>{

        let cursos = HashMap::from([
            ("Matematicas".to_string(), 0.0),
            ("Historia".to_string(), 0.0),
            ("linguistica".to_string(), 0.0),
            ("Religion".to_string(), 0.0),
            ("Ciencias".to_string(), 0.0),
            ("EPT".to_string(), 0.0),
        ]);
        return cursos;
    } 
}

mod registro{
    use std::collections::HashMap;

    use crate::{utils, obj};
    pub fn registrar_estudiante(datos: &mut HashMap<String, HashMap<String,f64>>){
        let nombre: String = utils::leer_nombre();

        if utils::validar_nombre1(&nombre, &datos){
            datos.insert(nombre, obj::obj_alumno());
            println!("Estudiante registrado correctamente");
        }

        utils::pausar();
    }

    pub fn agregar_estudiante(datos: &mut HashMap<String, HashMap<String,f64>>){
        let nombre: String = utils::leer_nombre();
        
        if utils::validar_nombre(&nombre, datos){
            let asignatura = utils::leer_asignatura();
            let mensaje = format!("Ingrese la nota de la asignatura {} : ", asignatura);
            let nota = utils::leer_nota(&mensaje);

            datos.get_mut(&nombre).unwrap().insert(asignatura, nota);
            println!("Asignatura y nota agregada correctamente");
        }
        utils::pausar();

    }
    pub fn retirar_estudiante(datos: &mut HashMap<String, HashMap<String,f64>>){
        let nombre: String = utils::leer_nombre();

        if utils::validar_nombre(&nombre, datos){
            datos.remove(&nombre);
            println!("Estudiante retirado correctamente");
        }
        utils::pausar();
    }
}

mod modificar{
    use std::collections::HashMap;

    use crate::utils;

    pub fn modifcar_nombre(datos : &mut HashMap<String, HashMap<String,f64>>){
        let nombre: String= utils::leer_nombre();

        if utils::validar_nombre(&nombre, datos){
            utils::limpiar_pantalla();
            println!("Ingrese el nuevo nombre del estudiante : ");
            let nombreaux = utils::leer_nombre();
            if utils::validar_nombre1(&nombreaux, datos){
                let aux = datos.get(&nombre).unwrap().clone();
                datos.remove(&nombre);
                datos.insert(nombreaux, aux);
                println!("Nombre modificado correctamente");
            }
        }
        utils::pausar();
    }

    pub fn modificar_asignaturas(datos : &mut HashMap<String, HashMap<String,f64>>){
        let nombre: String= utils::leer_nombre();

        if utils::validar_nombre(&nombre, datos){
            let asignatura = utils::leer_asignatura();
            println!("Ingrese la nueva asignatura : ");
            let nueva_asignatura = utils::leer_asignatura();
            let aux:f64  = *datos.get_mut(&nombre).unwrap().get(&asignatura).unwrap();
            datos.get_mut(&nombre).unwrap().remove(&asignatura);
            datos.get_mut(&nombre).unwrap().insert(nueva_asignatura, aux);
            println!("Asignatura modificada correctamente");
        }
        utils::pausar();
       
    }

    pub fn modificar_datos(datos : &mut HashMap<String, HashMap<String,f64>>){
        utils::limpiar_pantalla();
        println!("*****************************************************+**********");
        println!("* MODIFICAR DATOS                                              *");
        println!("*****************************************************+**********");
        println!("* 1. Modificar nombre                                          *");
        println!("* 2. Modificar asignaturas                                     *");
        println!("* 0. Salir                                                     *");
        println!("****************************************************************");
        println!("Selecciona una opción: ");

        let opcion = utils::leer_opcion();
        match opcion {
            1 => modifcar_nombre(datos),
            2 => modificar_asignaturas(datos),
            0 => return,
            _ => {
                println!("Opción no válida. Por favor, selecciona una opción del 0 al 2.");
                }
            }
    }
    pub fn modificar_nota(datos : &mut HashMap<String, HashMap<String,f64>>){
        let nombre: String = utils::leer_nombre();

        if utils::validar_nombre1(&nombre, datos){
            let asignatura = utils::leer_asignatura();
            let mensaje = format!("Ingrese la nueva nota de la asignatura {} : ", asignatura);
            let nota = utils::leer_nota(&mensaje);
            datos.get_mut(&nombre).unwrap().insert(asignatura, nota);
            println!("Nota modificada correctamente");
            utils::pausar();
        }
    }
}

mod mostrar{

    use crate::utils;
    use std::collections::HashMap;
    pub fn mostrar_ranquin(datos : &HashMap<String, HashMap<String,f64>>){
        let asignatura = utils::leer_asignatura();
        println!("Ranquin de la asignatura : {}", asignatura);

        let mut aux : Vec<(&String, &f64)> = Vec::new();

        for (nombre, cursos) in datos{
            if cursos.contains_key(&asignatura){
                aux.push((nombre, &cursos[&asignatura]));
            }
        }
        aux.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
        for (i, (nombre, nota)) in aux.iter().enumerate(){
            println!("{}. {} - {}", i+1, nombre, nota);
        }
        utils::pausar();
        
    }

    pub fn mostrar_tercio(datos: &HashMap<String, HashMap<String,f64>>){
        let mut aux : Vec<(&String, f64)> = Vec::new();

        for (nombre, cursos) in datos{
            let suma: f64 = cursos.values().sum();
            let cantidad: f64 = cursos.len() as f64;
            let promedio: f64 = suma / cantidad;
            aux.push((nombre, promedio));
        }
        aux.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let tercio: usize = aux.len() / 3;
        println!("Lista del tercio superior : ");
        for (i, (nombre, promedio)) in aux.iter().take(tercio).enumerate(){
            println!("{}. {} - {:.1}", i+1, nombre, promedio);
        }
        utils::pausar();
    }

    pub fn mostrar_desaprobados(datos: &HashMap<String, HashMap<String,f64>>){
        let asignatura = utils::leer_asignatura();
        println!("Lista de estudiantes desaprobados en la asignatura : {}", asignatura);

        for (i,(nombre, curso)) in datos.iter().enumerate(){
            if curso.contains_key(&asignatura){
                if curso[&asignatura] < 11.0{
                    println!("{} - {} - {}",i+1, nombre, curso[&asignatura]);
                }
            }
        }
        utils::pausar();
    }
}

mod utils {
    use std::{collections::HashMap, io};
    pub fn leer_nombre() -> String{
        println!("Ingrese el nombre del estudiante : ");

        let mut input: String = String::new();

        io::stdin().read_line(&mut input).expect("Error al leer");

        return  input.trim().to_string();
    }
    pub fn leer_nota(mensaje: &str) -> f64 {
        loop {
            println!("{}", mensaje);
            let mut input = String::new();

            io::stdin().read_line(&mut input).expect("Error al leer");

            let nro: f64 = input.trim().parse().expect("Debe ingresar un numero valido");

            if nro >=0.0 && nro <=20.0{
                return nro;
            }else{
                println!("Error :  la nota debe estar en el intervalo de 0.0 a 20.0")
            }
        }
    }
    pub fn leer_opcion() -> u32 {
        loop {
            let mut input = String::new();

            io::stdin().read_line(&mut input).expect("Error al leer la linea");

            let nro : u32 = input.trim().parse().expect("Ingrese un numero valido");
            
            return  nro;
        }
    }
    pub fn pausar() {
        println!("\nPresiona Enter para continuar...");
        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);
    }
    pub fn limpiar_pantalla() {
        // \x1B: codigo de escape
        // [2J: limpiar limpiar_pantalla
        // [1;1H: mueve cursor a la posicion inicial
        print!("\x1B[2J\x1B[1;1H");
    }
    pub fn validar_nombre(nombre : &String, datos: &HashMap<String, HashMap<String,f64>>) -> bool{
        if datos.contains_key(nombre){
            return true;
        }
        else{
            println!("Error: el estudiante no existe");
            return false;
        }

    }
    pub fn validar_nombre1(nombre : &String, datos: &HashMap<String, HashMap<String,f64>>) -> bool{
        if datos.contains_key(nombre){
            println!("Error: el estudiante ya existe");
            return false;
            
        }
        else{
            return true;
        }

    }
    pub fn leer_asignatura() -> String{
        println!("Las asignaturas por defecto son : ");
        println!("Matematica, Historia, Linguisitca, Religion, Ciencias, EPT");
        
        loop {
            println!("Desea agregar otra materia S/N : ");
            let mut input: String = String::new();

            io::stdin().read_line(&mut input).expect("Error al leer");
            limpiar_pantalla();
            if input.trim().to_string() == "S"{
                input.clear();
                println!("Ingrese la nueva asignatura : ");
                io::stdin().read_line(&mut input).expect("Error al leer");
                return input.trim().to_string();
            }else if input.trim().to_string() == "N"{
                input.clear();
                println!("Ingrese la asignatura existente : ");
                io::stdin().read_line(&mut input).expect("Error al leer");
                return input.trim().to_string();
            }else{
                println!("Error: la opcion no es valida");
            }
        }
        
    }
}


mod menu {
    use std::collections::HashMap;

    use crate::{mostrar,modificar,registro};
    pub fn mostrar_menu() {
        println!("*****************************************************+**********");
        println!("* REGISTRO DE NOTAS                                            *");
        println!("*****************************************************+**********");
        println!("* 1. Registar estudiante                                       *");
        println!("* 2. Agregar asignatura y nota                                 *");
        println!("* 3. Retirar estudiante                                        *");
        println!("* 4. Modificar datos de un estudiante                          *");
        println!("* 5. Modificar nota de un estudiante                           *");
        println!("* 6. Mostrar el ranquin de notas en una asignatura             *");
        println!("* 7. Mostrar la lista de alumnos en tercio superior            *");
        println!("* 8. Mostrar lista de estudiantes desaprobados por asignatura  *");
        println!("* 0. Salir                                                     *");
        println!("****************************************************************");
        println!("Selecciona una opción: ");
    }
    pub fn procesar_opcion(opcion: u32, datos : &mut HashMap<String, HashMap<String,f64>>) -> bool {
        match opcion {
            1 => registro::registrar_estudiante(datos),
            2 => registro::agregar_estudiante(datos),
            3 => registro::retirar_estudiante(datos),
            4 => modificar::modificar_datos(datos),
            5 => modificar::modificar_nota(datos),
            6 => mostrar::mostrar_ranquin(datos),
            7 => mostrar::mostrar_tercio(datos),
            8 => mostrar::mostrar_desaprobados(datos),
            0 => {
                println!("¡Gracias por usar el registro de notas!");
                return false;
            }
            _ => {
                println!(
                    "Opción no válida. Por favor, selecciona una
opción del 0 al 7."
                );
            }
        }
        true
    }

}
fn main() {
    use std::collections::HashMap;
    let mut datos  : HashMap<String, HashMap<String,f64>> = HashMap::new();

    datos.insert("Carlos Ramirez".to_string(), HashMap::from([
        ("Matematicas".to_string(), 15.0),
        ("Historia".to_string(), 12.0),
        ("linguistica".to_string(), 14.0),
        ("Religion".to_string(), 10.0),
        ("Ciencias".to_string(), 18.0),
        ("EPT".to_string(), 20.0),
    ]));

    datos.insert("Ana Torres".to_string(), HashMap::from([
        ("Matematicas".to_string(), 19.0),
        ("Historia".to_string(), 17.0),
        ("linguistica".to_string(), 20.0),
        ("Religion".to_string(), 15.0),
        ("Ciencias".to_string(), 16.0),
        ("EPT".to_string(), 18.0),
    ]));
    
    datos.insert("Luis Fernandez".to_string(), HashMap::from([
        ("Matematicas".to_string(), 8.0),
        ("Historia".to_string(), 10.0),
        ("linguistica".to_string(), 9.0),
        ("Religion".to_string(), 14.0),
        ("Ciencias".to_string(), 11.0),
        ("EPT".to_string(), 13.0),
    ]));

    loop {
        utils::limpiar_pantalla();
        menu::mostrar_menu();
        let opcion = utils::leer_opcion();
        if !menu::procesar_opcion(opcion, &mut datos) {
            break;
        }
    }
}