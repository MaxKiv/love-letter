#![no_std]

use defmt::Format;
use serde::{Deserialize, Serialize};
use uom::si::{
    f32::{Frequency, Pressure},
    frequency::hertz,
    pressure::millibar,
};

pub const ADC_COUNTS: u16 = (1 << 12) - 1; // 4096
pub const COUNT_DISPLAY_FACTOR: u16 = ADC_COUNTS / 10;
pub const REPORT_BYTES: usize = core::mem::size_of::<Report>();
pub const SETPOINT_BYTES: usize = core::mem::size_of::<Setpoint>();
pub const BAUDRATE: u32 = 115200;

pub const SYSTOLE_RATIO_DEFAULT: f32 = 3.0 / 7.0;

pub fn serialize_report(report: Report, buf: &mut [u8]) -> postcard::Result<&mut [u8]> {
    postcard::to_slice_cobs(&report, buf)
}

pub fn deserialize_report(buf: &mut [u8]) -> postcard::Result<Report> {
    postcard::from_bytes_cobs(buf)
}

pub fn serialize_setpoint(setpoint: Setpoint, buf: &mut [u8]) -> postcard::Result<&mut [u8]> {
    postcard::to_slice_cobs(&setpoint, buf)
}

pub fn deserialize_setpoint(buf: &mut [u8]) -> postcard::Result<Setpoint> {
    postcard::from_bytes_cobs(buf)
}

#[derive(Deserialize, Serialize, Clone, Format, Debug)]
pub struct Report {
    pub setpoint: Setpoint,
    pub app_state: AppState,
    pub measurements: Measurements,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct Setpoint {
    // pub current_time: DateTimeWrapper,
    pub mockloop_setpoint: MockloopSetpoint,
    pub heart_controller_setpoint: HeartControllerSetpoint,
}

/// Setpoint for the mockloop hemodynamics controller
#[derive(Debug, Deserialize, Serialize, Clone, Copy, Default, PartialEq)]
pub struct MockloopSetpoint {
    pub enable: bool,
    pub systemic_resistance: f32,
    pub pulmonary_resistance: f32,
    pub systemic_afterload_compliance: u16,  // Adc Counts
    pub pulmonary_afterload_compliance: u16, // Adc Counts
}

/// Setpoint for the pneumatic heart prototype controller
#[derive(Debug, Deserialize, Serialize, Clone, Default, PartialEq)]
pub struct HeartControllerSetpoint {
    /// Enable the controller?
    pub enable: bool,
    /// Desired heart rate
    pub heart_rate: Frequency,
    /// Desired regulator pressure
    pub pressure: u16, // Adc Counts
    /// Ratio of systole duration to total cardiac phase duration
    /// NOTE: usually 3/7
    pub systole_ratio: f32,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Measurements {
    /// Microseconds since boot of mcu
    pub timestamp: u64,

    pub heart_actual_pressure: u16,                // Adc Counts
    pub systemic_compliance_actual_pressure: u16,  // Adc Counts
    pub pulmonary_compliance_actual_pressure: u16, // Adc Counts
    pub systemic_flow: u16,                        // Adc Counts
    pub pulmonary_flow: u16,                       // Adc Counts
    pub systemic_preload_pressure: u16,            // Adc Counts
    pub systemic_afterload_pressure: u16,          // Adc Counts
    pub pulmonary_preload_pressure: u16,           // Adc Counts
    pub pulmonary_afterload_pressure: u16,         // Adc Counts
}

#[derive(PartialEq, Clone, Copy, Deserialize, Serialize, Format, Default, Debug)]
pub enum AppState {
    #[default]
    StandBy,
    Running(f32), // Frequency in Hz
    Fault,
}

// Format impls from here
impl Format for Measurements {
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(
            fmt,
            "Measurement(\n
            \ttime: {}ms\n
            \tactual pressure: heart {}, pul {}, sys {}\n
            \tflows: sf {}, pf {}\n
            \tpressures: spp {}, sap {}, ppp {}, pap {}\n
            )",
            self.timestamp / 1000,
            self.heart_actual_pressure / COUNT_DISPLAY_FACTOR,
            self.pulmonary_compliance_actual_pressure / COUNT_DISPLAY_FACTOR,
            self.systemic_compliance_actual_pressure / COUNT_DISPLAY_FACTOR,
            self.systemic_flow / COUNT_DISPLAY_FACTOR,
            self.pulmonary_flow / COUNT_DISPLAY_FACTOR,
            self.systemic_preload_pressure / COUNT_DISPLAY_FACTOR,
            self.systemic_afterload_pressure / COUNT_DISPLAY_FACTOR,
            self.pulmonary_preload_pressure / COUNT_DISPLAY_FACTOR,
            self.pulmonary_afterload_pressure / COUNT_DISPLAY_FACTOR,
        );
    }
}

impl Format for Setpoint {
    fn format(&self, fmt: defmt::Formatter) {
        use defmt::write;

        write!(fmt, "Setpoint( Heart: ");
        let heart_sp = &self.heart_controller_setpoint;
        if heart_sp.enable {
            write!(
                fmt,
                "(rate: hr: {}hz,  pressure: {}%, systole_ratio: {})",
                heart_sp.heart_rate.get::<hertz>(),
                heart_sp.pressure / COUNT_DISPLAY_FACTOR,
                heart_sp.systole_ratio,
            );
        } else {
            write!(fmt, "DISABLED");
        }
        write!(fmt, ", ");

        write!(fmt, "Loop: ");
        let loop_sp = &self.mockloop_setpoint;
        if loop_sp.enable {
            write!(
                fmt,
                "(resistance sys/pul: {}/{}, compliance sys {}% pul {}%)",
                loop_sp.systemic_resistance,
                loop_sp.pulmonary_resistance,
                loop_sp.systemic_afterload_compliance / COUNT_DISPLAY_FACTOR,
                loop_sp.pulmonary_afterload_compliance / COUNT_DISPLAY_FACTOR,
            );
        } else {
            write!(fmt, "DISABLED");
        }

        write!(fmt, " )");
    }
}
