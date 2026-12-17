// Sem janela de terminal no Windows (versão final).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    reserva_labs_lib::run()
}
