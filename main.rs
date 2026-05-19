#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]

use core::cell::RefCell;
use avr_device::interrupt::{self, Mutex};
use panic_halt as _;

// Variables globales pour l'interruption
static ADC_VALUE: Mutex<RefCell<u16>> = Mutex::new(RefCell::new(0));
static TEMPERATURE: Mutex<RefCell<u8>> = Mutex::new(RefCell::new(0));
static LED_STATE: Mutex<RefCell<bool>> = Mutex::new(RefCell::new(false));

#[avr_device::entry]
fn main() -> ! {
    let dp = avr_device::atmega328p::Peripherals::take().unwrap();

    // ==========================================
    // CONFIGURATION DES PORTS GPIO
    // ==========================================
    
    // PORTB (B0-B7) pour les sorties BCD des afficheurs
    // B0-B3 pour unités, B4-B7 pour dizaines
    dp.PORTB.ddrb.write(|w| unsafe { w.bits(0xFF) }); // B0-B7 tous en sortie
    dp.PORTB.portb.write(|w| unsafe { w.bits(0x00) });
    
    // PORTD pour le bouton et la LED
    // PD2 entrée avec pull-up (bouton)
    // PD3 sortie (LED D1)
    dp.PORTD.ddrd.write(|w| {
        w.pd3().set_bit()  // PD3 en sortie (LED)
         .pd2().clear_bit() // PD2 en entrée (bouton)
    });
    dp.PORTD.portd.write(|w| w.pd2().set_bit()); // Activer pull-up sur PD2

    // ==========================================
    // CONFIGURATION DE L'INTERRUPTION EXTERNE INT0
    // ==========================================
    
    // Configuration du bouton sur PD2 (INT0)
    dp.EXINT.eicra.write(|w| {
        w.isc0().bits(0x02) // Front descendant pour INT0
    });
    
    dp.EXINT.eimsk.write(|w| w.int0().set_bit()); // Activer INT0

    // ==========================================
    // CONFIGURATION DU TIMER1 POUR 100ms
    // ==========================================
    
    const TIMER_PRELOAD: u16 = 59286; // CKDIV8 DÉSACTIVÉ
    // const TIMER_PRELOAD: u16 = 53035; // CKDIV8 ACTIVÉ
    
    dp.TC1.tccr1a.write(|w| unsafe { w.bits(0) }); // Mode normal
    dp.TC1.tccr1b.write(|w| w.cs1().prescale_256()); // Prescaler 256
    dp.TC1.tcnt1.write(|w| w.bits(TIMER_PRELOAD)); // Valeur initiale
    dp.TC1.timsk1.write(|w| w.toie1().set_bit()); // Active l'interruption overflow

    // ==========================================
    // CONFIGURATION DE L'ADC
    // ==========================================
    
    // Configurer la référence externe (AREF = 4V)
    dp.ADC.admux.write(|w| {
        w.refs().aref()  // Référence externe sur AREF
         .adlar().clear_bit()  // Justification à droite (10 bits)
         .mux().adc0()  // Canal ADC0 (PC0/Pin A0)
    });
    
    // Activer l'ADC et configurer le prescaler
    dp.ADC.adcsra.write(|w| {
        w.aden().set_bit()  // Active l'ADC
         .adie().set_bit()  // Active l'interruption de fin de conversion
         .adps().prescaler_128()  // Prescaler 128
    });
    
    // Désactiver le mode digital sur ADC0
    dp.ADC.didr0.write(|w| w.adc0d().set_bit());

    // ==========================================
    // CONFIGURATION DE L'UART (USART) - RX SEULEMENT SUR PD1
    // ==========================================
    
    // Baud rate = 9600
    // UBRR = (F_CPU / (16 * BAUD)) - 1
    // UBRR = (16000000 / (16 * 9600)) - 1 = 103
    const UBRR: u16 = 103;
    
    dp.USART0.ubrr0.write(|w| w.bits(UBRR)); // Configurer baud rate
    
    dp.USART0.ucsr0b.write(|w| {
        w.rxen0().set_bit()   // Active la réception seulement
         .rxcie0().set_bit()  // Active l'interruption réception
    });
    
    dp.USART0.ucsr0c.write(|w| {
        w.ucsz0().bits(0x03)  // 8 bits de données
    });

    // ==========================================
    // ACTIVATION DES INTERRUPTIONS GLOBALES
    // ==========================================
    unsafe { interrupt::enable() };

    // ==========================================
    // BOUCLE PRINCIPALE
    // ==========================================
    loop {
        // Lire la température calculée
        let temp = interrupt::free(|cs| {
            *TEMPERATURE.borrow(cs).borrow()
        });
        
        // Séparer dizaines et unités
        let dizaines = (temp / 10) & 0x0F;  // 4 bits pour dizaines
        let unites = (temp % 10) & 0x0F;   // 4 bits pour unités
        
        // Lire l'état de la LED
        let led_state = interrupt::free(|cs| {
            *LED_STATE.borrow(cs).borrow()
        });
        
        // Construire la valeur pour PORTB
        // B0-B3 : unités
        // B4-B7 : dizaines
        let portb_value = (dizaines << 4) | unites;
        
        // Écrire sur PORTB
        dp.PORTB.portb.write(|w| unsafe { w.bits(portb_value) });
        
        // Écrire sur PORTD pour la LED PD3
        if led_state {
            dp.PORTD.portd.write(|w| w.pd3().set_bit()); // LED allumée
        } else {
            dp.PORTD.portd.write(|w| w.pd3().clear_bit()); // LED éteinte
        }
        
        // Petite pause pour stabilité
        delay_ms(10);
    }
}

// ==========================================
// INTERRUPTION UART - RÉCEPTION SUR PD1
// ==========================================
#[avr_device::interrupt(atmega328p)]
fn USART_RX() {
    let dp = unsafe { avr_device::atmega328p::Peripherals::steal() };
    
    // Lire le caractère reçu sur PD1 (RX)
    let _received = dp.USART0.udr0.read().bits();
    
    // Traiter les données reçues si nécessaire
}
#[avr_device::interrupt(atmega328p)]
fn INT0() {
    // Toggle l'état de la LED
    interrupt::free(|cs| {
        let mut led = LED_STATE.borrow(cs).borrow_mut();
        *led = !*led;
    });
}

// ==========================================
// INTERRUPTION TIMER1 OVERFLOW (100ms)
// ==========================================
#[avr_device::interrupt(atmega328p)]
fn TIMER1_OVF() {
    let dp = unsafe { avr_device::atmega328p::Peripherals::steal() };
    
    const TIMER_PRELOAD: u16 = 59286; // Adapter selon CKDIV8
    // const TIMER_PRELOAD: u16 = 53035; // Si CKDIV8 activé
    
    dp.TC1.tcnt1.write(|w| w.bits(TIMER_PRELOAD));
    
    // Lancer une nouvelle conversion ADC
    dp.ADC.adcsra.modify(|_, w| w.adsc().set_bit());
}

// ==========================================
// INTERRUPTION ADC - FIN DE CONVERSION
// ==========================================
#[avr_device::interrupt(atmega328p)]
fn ADC() {
    let dp = unsafe { avr_device::atmega328p::Peripherals::steal() };
    
    // Lire la valeur ADC (10 bits)
    let adc_value = dp.ADC.adc.read().bits();
    
    // Stocker la valeur ADC
    interrupt::free(|cs| {
        ADC_VALUE.borrow(cs).replace(adc_value);
    });
    
    // Calculer la température : Tc = adc_value * 25 >> 6
    // LM35 : 10mV/°C
    // Avec Vref=4V et 10 bits : résolution = 4V/1024 = 3.9mV
    let temp_calc = (adc_value * 25) >> 6;
    let temp = if temp_calc > 99 { 99 } else { temp_calc as u8 };
    
    // Stocker la température
    interrupt::free(|cs| {
        TEMPERATURE.borrow(cs).replace(temp);
    });
}

// ==========================================
// FONCTION DE DÉLAI (approximative)
// ==========================================
fn delay_ms(ms: u16) {
    for _ in 0..ms {
        delay_us(1000);
    }
}

fn delay_us(us: u16) {
    for _ in 0..(us * 4) {
        unsafe {
            core::ptr::read_volatile(&0u8);
        }
    }
}
