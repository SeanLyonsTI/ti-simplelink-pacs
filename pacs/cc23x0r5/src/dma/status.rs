#[doc = "Register `STATUS` reader"]
pub type R = crate::R<StatusSpec>;
#[doc = "Shows the enable status of the controller as configured by CFG.MASTERENABLE:\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Masterenable {
    #[doc = "1: Controller is enabled"]
    En = 1,
    #[doc = "0: Controller is disabled"]
    Dis = 0,
}
impl From<Masterenable> for bool {
    #[inline(always)]
    fn from(variant: Masterenable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MASTERENABLE` reader - Shows the enable status of the controller as configured by CFG.MASTERENABLE:"]
pub type MasterenableR = crate::BitReader<Masterenable>;
impl MasterenableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Masterenable {
        match self.bits {
            true => Masterenable::En,
            false => Masterenable::Dis,
        }
    }
    #[doc = "Controller is enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Masterenable::En
    }
    #[doc = "Controller is disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Masterenable::Dis
    }
}
#[doc = "Field `STATE` reader - Current state of the control state machine. State can be one of the following: 0x0: Idle 0x1: Reading channel controller data 0x2: Reading source data end pointer 0x3: Reading destination data end pointer 0x4: Reading source data 0x5: Writing destination data 0x6: Waiting for uDMA request to clear 0x7: Writing channel controller data 0x8: Stalled 0x9: Done 0xA: Peripheral scatter-gather transition 0xB: Undefined ... 0xF: Undefined."]
pub type StateR = crate::FieldReader;
#[doc = "Field `TOTALCHANNELS` reader - Register value returns number of available uDMA channels minus one. For example a read out value of: 0x00: Show that the controller is configured to use 1 uDMA channel 0x01: Shows that the controller is configured to use 2 uDMA channels ... 0x1F: Shows that the controller is configured to use 32 uDMA channels (32-1=31=0x1F)"]
pub type TotalchannelsR = crate::FieldReader;
#[doc = "Field `TEST` reader - 0x0: Controller does not include the integration test logic 0x1: Controller includes the integration test logic 0x2: Undefined ... 0xF: Undefined"]
pub type TestR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - Shows the enable status of the controller as configured by CFG.MASTERENABLE:"]
    #[inline(always)]
    pub fn masterenable(&self) -> MasterenableR {
        MasterenableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 4:7 - Current state of the control state machine. State can be one of the following: 0x0: Idle 0x1: Reading channel controller data 0x2: Reading source data end pointer 0x3: Reading destination data end pointer 0x4: Reading source data 0x5: Writing destination data 0x6: Waiting for uDMA request to clear 0x7: Writing channel controller data 0x8: Stalled 0x9: Done 0xA: Peripheral scatter-gather transition 0xB: Undefined ... 0xF: Undefined."]
    #[inline(always)]
    pub fn state(&self) -> StateR {
        StateR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 16:20 - Register value returns number of available uDMA channels minus one. For example a read out value of: 0x00: Show that the controller is configured to use 1 uDMA channel 0x01: Shows that the controller is configured to use 2 uDMA channels ... 0x1F: Shows that the controller is configured to use 32 uDMA channels (32-1=31=0x1F)"]
    #[inline(always)]
    pub fn totalchannels(&self) -> TotalchannelsR {
        TotalchannelsR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 28:31 - 0x0: Controller does not include the integration test logic 0x1: Controller includes the integration test logic 0x2: Undefined ... 0xF: Undefined"]
    #[inline(always)]
    pub fn test(&self) -> TestR {
        TestR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "Status Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`status::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatusSpec;
impl crate::RegisterSpec for StatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`status::R`](R) reader structure"]
impl crate::Readable for StatusSpec {}
#[doc = "`reset()` method sets STATUS to value 0x0007_0000"]
impl crate::Resettable for StatusSpec {
    const RESET_VALUE: u32 = 0x0007_0000;
}
