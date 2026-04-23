#[doc = "Register `CSTA` reader"]
pub type R = crate::R<CstaSpec>;
#[doc = "This field reflects the I2C busy status Note: The I2C controller requires four CLKSVT clock cycles to assert the BUSY status after I2C controller operation has been initiated through a write into CCTL register. Hence after programming CCTL register, application is requested to wait for four CLKSVT clock cycles before issuing a controller status inquiry through a read from CSTA register. Any prior inquiry would result in wrong status being reported.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    #[doc = "1: The controller is busy"]
    Set = 1,
    #[doc = "0: The controller is idle"]
    Clr = 0,
}
impl From<Busy> for bool {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSY` reader - This field reflects the I2C busy status Note: The I2C controller requires four CLKSVT clock cycles to assert the BUSY status after I2C controller operation has been initiated through a write into CCTL register. Hence after programming CCTL register, application is requested to wait for four CLKSVT clock cycles before issuing a controller status inquiry through a read from CSTA register. Any prior inquiry would result in wrong status being reported."]
pub type BusyR = crate::BitReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busy {
        match self.bits {
            true => Busy::Set,
            false => Busy::Clr,
        }
    }
    #[doc = "The controller is busy"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Busy::Set
    }
    #[doc = "The controller is idle"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Busy::Clr
    }
}
#[doc = "This field reflects the error status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Err {
    #[doc = "1: An error occurred with the last operation"]
    Set = 1,
    #[doc = "0: No error was detected on the last operation"]
    Clr = 0,
}
impl From<Err> for bool {
    #[inline(always)]
    fn from(variant: Err) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ERR` reader - This field reflects the error status"]
pub type ErrR = crate::BitReader<Err>;
impl ErrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Err {
        match self.bits {
            true => Err::Set,
            false => Err::Clr,
        }
    }
    #[doc = "An error occurred with the last operation"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Err::Set
    }
    #[doc = "No error was detected on the last operation"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Err::Clr
    }
}
#[doc = "This field reflects the address acknowledge status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adrackn {
    #[doc = "1: The transmitted address was not acknowledged"]
    Set = 1,
    #[doc = "0: The transmitted address was acknowledged"]
    Clr = 0,
}
impl From<Adrackn> for bool {
    #[inline(always)]
    fn from(variant: Adrackn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADRACKN` reader - This field reflects the address acknowledge status"]
pub type AdracknR = crate::BitReader<Adrackn>;
impl AdracknR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adrackn {
        match self.bits {
            true => Adrackn::Set,
            false => Adrackn::Clr,
        }
    }
    #[doc = "The transmitted address was not acknowledged"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Adrackn::Set
    }
    #[doc = "The transmitted address was acknowledged"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Adrackn::Clr
    }
}
#[doc = "This field contains Data acknowledge status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Datackn {
    #[doc = "1: The transmitted data was not acknowledged"]
    Set = 1,
    #[doc = "0: The transmitted data was acknowledged"]
    Clr = 0,
}
impl From<Datackn> for bool {
    #[inline(always)]
    fn from(variant: Datackn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DATACKN` reader - This field contains Data acknowledge status"]
pub type DatacknR = crate::BitReader<Datackn>;
impl DatacknR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Datackn {
        match self.bits {
            true => Datackn::Set,
            false => Datackn::Clr,
        }
    }
    #[doc = "The transmitted data was not acknowledged"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Datackn::Set
    }
    #[doc = "The transmitted data was acknowledged"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Datackn::Clr
    }
}
#[doc = "The filed specifies the arbitration status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arblst {
    #[doc = "1: The controller lost arbitration."]
    Set = 1,
    #[doc = "0: The controller won arbitration."]
    Clr = 0,
}
impl From<Arblst> for bool {
    #[inline(always)]
    fn from(variant: Arblst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ARBLST` reader - The filed specifies the arbitration status"]
pub type ArblstR = crate::BitReader<Arblst>;
impl ArblstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Arblst {
        match self.bits {
            true => Arblst::Set,
            false => Arblst::Clr,
        }
    }
    #[doc = "The controller lost arbitration."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Arblst::Set
    }
    #[doc = "The controller won arbitration."]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Arblst::Clr
    }
}
#[doc = "This field specifies whether I2C is idle or not\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idle {
    #[doc = "1: The controller is idle."]
    Set = 1,
    #[doc = "0: The controller is not idle."]
    Clr = 0,
}
impl From<Idle> for bool {
    #[inline(always)]
    fn from(variant: Idle) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IDLE` reader - This field specifies whether I2C is idle or not"]
pub type IdleR = crate::BitReader<Idle>;
impl IdleR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Idle {
        match self.bits {
            true => Idle::Set,
            false => Idle::Clr,
        }
    }
    #[doc = "The controller is idle."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Idle::Set
    }
    #[doc = "The controller is not idle."]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Idle::Clr
    }
}
#[doc = "Bus busy Note:The bit changes based on the CCTRL.START and CCTRL.STOP conditions.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busbsy {
    #[doc = "1: The bus is busy."]
    Set = 1,
    #[doc = "0: The bus is idle."]
    Clr = 0,
}
impl From<Busbsy> for bool {
    #[inline(always)]
    fn from(variant: Busbsy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSBSY` reader - Bus busy Note:The bit changes based on the CCTRL.START and CCTRL.STOP conditions."]
pub type BusbsyR = crate::BitReader<Busbsy>;
impl BusbsyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busbsy {
        match self.bits {
            true => Busbsy::Set,
            false => Busbsy::Clr,
        }
    }
    #[doc = "The bus is busy."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Busbsy::Set
    }
    #[doc = "The bus is idle."]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Busbsy::Clr
    }
}
impl R {
    #[doc = "Bit 0 - This field reflects the I2C busy status Note: The I2C controller requires four CLKSVT clock cycles to assert the BUSY status after I2C controller operation has been initiated through a write into CCTL register. Hence after programming CCTL register, application is requested to wait for four CLKSVT clock cycles before issuing a controller status inquiry through a read from CSTA register. Any prior inquiry would result in wrong status being reported."]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This field reflects the error status"]
    #[inline(always)]
    pub fn err(&self) -> ErrR {
        ErrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This field reflects the address acknowledge status"]
    #[inline(always)]
    pub fn adrackn(&self) -> AdracknR {
        AdracknR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - This field contains Data acknowledge status"]
    #[inline(always)]
    pub fn datackn(&self) -> DatacknR {
        DatacknR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The filed specifies the arbitration status"]
    #[inline(always)]
    pub fn arblst(&self) -> ArblstR {
        ArblstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - This field specifies whether I2C is idle or not"]
    #[inline(always)]
    pub fn idle(&self) -> IdleR {
        IdleR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Bus busy Note:The bit changes based on the CCTRL.START and CCTRL.STOP conditions."]
    #[inline(always)]
    pub fn busbsy(&self) -> BusbsyR {
        BusbsyR::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "Controller status This register functions as a controller status register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`csta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CstaSpec;
impl crate::RegisterSpec for CstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`csta::R`](R) reader structure"]
impl crate::Readable for CstaSpec {}
#[doc = "`reset()` method sets CSTA to value 0x20"]
impl crate::Resettable for CstaSpec {
    const RESET_VALUE: u32 = 0x20;
}
