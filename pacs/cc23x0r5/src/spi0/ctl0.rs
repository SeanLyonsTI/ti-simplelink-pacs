#[doc = "Register `CTL0` reader"]
pub type R = crate::R<Ctl0Spec>;
#[doc = "Register `CTL0` writer"]
pub type W = crate::W<Ctl0Spec>;
#[doc = "Data size select. The applicable DSS values for controller mode operation are 0x3 to 0xF and for peripheral mode operation are 0x6 to 0xF. DSS values 0x0 to 0x2 are reserved and must not be used.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dss {
    #[doc = "15: 16-bits data size"]
    Bits16 = 15,
    #[doc = "14: 15-bits data size"]
    Bits15 = 14,
    #[doc = "13: 14-bits data size"]
    Bits14 = 13,
    #[doc = "12: 13-bits data size"]
    Bits13 = 12,
    #[doc = "11: 12-bits data size"]
    Bits12 = 11,
    #[doc = "10: 11-bits data size"]
    Bits11 = 10,
    #[doc = "9: 10-bits data size"]
    Bits10 = 9,
    #[doc = "8: 9-bits data size"]
    Bits9 = 8,
    #[doc = "7: 8-bits data size"]
    Bits8 = 7,
    #[doc = "6: 7-bits data size"]
    Bits7 = 6,
    #[doc = "5: 6-bits data size"]
    Bits6 = 5,
    #[doc = "4: 5-bits data size"]
    Bits5 = 4,
    #[doc = "3: 4-bits data size"]
    Bits4 = 3,
}
impl From<Dss> for u8 {
    #[inline(always)]
    fn from(variant: Dss) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dss {
    type Ux = u8;
}
impl crate::IsEnum for Dss {}
#[doc = "Field `DSS` reader - Data size select. The applicable DSS values for controller mode operation are 0x3 to 0xF and for peripheral mode operation are 0x6 to 0xF. DSS values 0x0 to 0x2 are reserved and must not be used."]
pub type DssR = crate::FieldReader<Dss>;
impl DssR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dss> {
        match self.bits {
            15 => Some(Dss::Bits16),
            14 => Some(Dss::Bits15),
            13 => Some(Dss::Bits14),
            12 => Some(Dss::Bits13),
            11 => Some(Dss::Bits12),
            10 => Some(Dss::Bits11),
            9 => Some(Dss::Bits10),
            8 => Some(Dss::Bits9),
            7 => Some(Dss::Bits8),
            6 => Some(Dss::Bits7),
            5 => Some(Dss::Bits6),
            4 => Some(Dss::Bits5),
            3 => Some(Dss::Bits4),
            _ => None,
        }
    }
    #[doc = "16-bits data size"]
    #[inline(always)]
    pub fn is_bits_16(&self) -> bool {
        *self == Dss::Bits16
    }
    #[doc = "15-bits data size"]
    #[inline(always)]
    pub fn is_bits_15(&self) -> bool {
        *self == Dss::Bits15
    }
    #[doc = "14-bits data size"]
    #[inline(always)]
    pub fn is_bits_14(&self) -> bool {
        *self == Dss::Bits14
    }
    #[doc = "13-bits data size"]
    #[inline(always)]
    pub fn is_bits_13(&self) -> bool {
        *self == Dss::Bits13
    }
    #[doc = "12-bits data size"]
    #[inline(always)]
    pub fn is_bits_12(&self) -> bool {
        *self == Dss::Bits12
    }
    #[doc = "11-bits data size"]
    #[inline(always)]
    pub fn is_bits_11(&self) -> bool {
        *self == Dss::Bits11
    }
    #[doc = "10-bits data size"]
    #[inline(always)]
    pub fn is_bits_10(&self) -> bool {
        *self == Dss::Bits10
    }
    #[doc = "9-bits data size"]
    #[inline(always)]
    pub fn is_bits_9(&self) -> bool {
        *self == Dss::Bits9
    }
    #[doc = "8-bits data size"]
    #[inline(always)]
    pub fn is_bits_8(&self) -> bool {
        *self == Dss::Bits8
    }
    #[doc = "7-bits data size"]
    #[inline(always)]
    pub fn is_bits_7(&self) -> bool {
        *self == Dss::Bits7
    }
    #[doc = "6-bits data size"]
    #[inline(always)]
    pub fn is_bits_6(&self) -> bool {
        *self == Dss::Bits6
    }
    #[doc = "5-bits data size"]
    #[inline(always)]
    pub fn is_bits_5(&self) -> bool {
        *self == Dss::Bits5
    }
    #[doc = "4-bits data size"]
    #[inline(always)]
    pub fn is_bits_4(&self) -> bool {
        *self == Dss::Bits4
    }
}
#[doc = "Field `DSS` writer - Data size select. The applicable DSS values for controller mode operation are 0x3 to 0xF and for peripheral mode operation are 0x6 to 0xF. DSS values 0x0 to 0x2 are reserved and must not be used."]
pub type DssW<'a, REG> = crate::FieldWriter<'a, REG, 4, Dss>;
impl<'a, REG> DssW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "16-bits data size"]
    #[inline(always)]
    pub fn bits_16(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits16)
    }
    #[doc = "15-bits data size"]
    #[inline(always)]
    pub fn bits_15(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits15)
    }
    #[doc = "14-bits data size"]
    #[inline(always)]
    pub fn bits_14(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits14)
    }
    #[doc = "13-bits data size"]
    #[inline(always)]
    pub fn bits_13(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits13)
    }
    #[doc = "12-bits data size"]
    #[inline(always)]
    pub fn bits_12(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits12)
    }
    #[doc = "11-bits data size"]
    #[inline(always)]
    pub fn bits_11(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits11)
    }
    #[doc = "10-bits data size"]
    #[inline(always)]
    pub fn bits_10(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits10)
    }
    #[doc = "9-bits data size"]
    #[inline(always)]
    pub fn bits_9(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits9)
    }
    #[doc = "8-bits data size"]
    #[inline(always)]
    pub fn bits_8(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits8)
    }
    #[doc = "7-bits data size"]
    #[inline(always)]
    pub fn bits_7(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits7)
    }
    #[doc = "6-bits data size"]
    #[inline(always)]
    pub fn bits_6(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits6)
    }
    #[doc = "5-bits data size"]
    #[inline(always)]
    pub fn bits_5(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits5)
    }
    #[doc = "4-bits data size"]
    #[inline(always)]
    pub fn bits_4(self) -> &'a mut crate::W<REG> {
        self.variant(Dss::Bits4)
    }
}
#[doc = "Frame format select\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Frf {
    #[doc = "3: MICROWIRE frame format"]
    Microwire = 3,
    #[doc = "2: TI synchronous serial frame format"]
    TiSync = 2,
    #[doc = "1: Motorola SPI frame format (4-wire mode)"]
    Motorola4wire = 1,
    #[doc = "0: Motorola SPI frame format (3-wire mode)"]
    Motorola3wire = 0,
}
impl From<Frf> for u8 {
    #[inline(always)]
    fn from(variant: Frf) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Frf {
    type Ux = u8;
}
impl crate::IsEnum for Frf {}
#[doc = "Field `FRF` reader - Frame format select"]
pub type FrfR = crate::FieldReader<Frf>;
impl FrfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Frf {
        match self.bits {
            3 => Frf::Microwire,
            2 => Frf::TiSync,
            1 => Frf::Motorola4wire,
            0 => Frf::Motorola3wire,
            _ => unreachable!(),
        }
    }
    #[doc = "MICROWIRE frame format"]
    #[inline(always)]
    pub fn is_microwire(&self) -> bool {
        *self == Frf::Microwire
    }
    #[doc = "TI synchronous serial frame format"]
    #[inline(always)]
    pub fn is_ti_sync(&self) -> bool {
        *self == Frf::TiSync
    }
    #[doc = "Motorola SPI frame format (4-wire mode)"]
    #[inline(always)]
    pub fn is_motorola_4wire(&self) -> bool {
        *self == Frf::Motorola4wire
    }
    #[doc = "Motorola SPI frame format (3-wire mode)"]
    #[inline(always)]
    pub fn is_motorola_3wire(&self) -> bool {
        *self == Frf::Motorola3wire
    }
}
#[doc = "Field `FRF` writer - Frame format select"]
pub type FrfW<'a, REG> = crate::FieldWriter<'a, REG, 2, Frf, crate::Safe>;
impl<'a, REG> FrfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "MICROWIRE frame format"]
    #[inline(always)]
    pub fn microwire(self) -> &'a mut crate::W<REG> {
        self.variant(Frf::Microwire)
    }
    #[doc = "TI synchronous serial frame format"]
    #[inline(always)]
    pub fn ti_sync(self) -> &'a mut crate::W<REG> {
        self.variant(Frf::TiSync)
    }
    #[doc = "Motorola SPI frame format (4-wire mode)"]
    #[inline(always)]
    pub fn motorola_4wire(self) -> &'a mut crate::W<REG> {
        self.variant(Frf::Motorola4wire)
    }
    #[doc = "Motorola SPI frame format (3-wire mode)"]
    #[inline(always)]
    pub fn motorola_3wire(self) -> &'a mut crate::W<REG> {
        self.variant(Frf::Motorola3wire)
    }
}
#[doc = "SCLK polarity (Motorola SPI frame format only).\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spo {
    #[doc = "1: SPI produces a steady state HI value on the SCLK"]
    Hi = 1,
    #[doc = "0: SPI produces a steady state LO value on the SCLK"]
    Lo = 0,
}
impl From<Spo> for bool {
    #[inline(always)]
    fn from(variant: Spo) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPO` reader - SCLK polarity (Motorola SPI frame format only)."]
pub type SpoR = crate::BitReader<Spo>;
impl SpoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spo {
        match self.bits {
            true => Spo::Hi,
            false => Spo::Lo,
        }
    }
    #[doc = "SPI produces a steady state HI value on the SCLK"]
    #[inline(always)]
    pub fn is_hi(&self) -> bool {
        *self == Spo::Hi
    }
    #[doc = "SPI produces a steady state LO value on the SCLK"]
    #[inline(always)]
    pub fn is_lo(&self) -> bool {
        *self == Spo::Lo
    }
}
#[doc = "Field `SPO` writer - SCLK polarity (Motorola SPI frame format only)."]
pub type SpoW<'a, REG> = crate::BitWriter<'a, REG, Spo>;
impl<'a, REG> SpoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "SPI produces a steady state HI value on the SCLK"]
    #[inline(always)]
    pub fn hi(self) -> &'a mut crate::W<REG> {
        self.variant(Spo::Hi)
    }
    #[doc = "SPI produces a steady state LO value on the SCLK"]
    #[inline(always)]
    pub fn lo(self) -> &'a mut crate::W<REG> {
        self.variant(Spo::Lo)
    }
}
#[doc = "SCLK phase (Motorola SPI frame format only). This bit selects the clock edge that captures data and enables it to change state. It has the most impact on the first bit transmitted by either permitting or not permitting a clock transition before the first data capture clock edge.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sph {
    #[doc = "1: Data is captured on the second clock edge transition."]
    Second = 1,
    #[doc = "0: Data is captured on the first clock edge transition."]
    First = 0,
}
impl From<Sph> for bool {
    #[inline(always)]
    fn from(variant: Sph) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPH` reader - SCLK phase (Motorola SPI frame format only). This bit selects the clock edge that captures data and enables it to change state. It has the most impact on the first bit transmitted by either permitting or not permitting a clock transition before the first data capture clock edge."]
pub type SphR = crate::BitReader<Sph>;
impl SphR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sph {
        match self.bits {
            true => Sph::Second,
            false => Sph::First,
        }
    }
    #[doc = "Data is captured on the second clock edge transition."]
    #[inline(always)]
    pub fn is_second(&self) -> bool {
        *self == Sph::Second
    }
    #[doc = "Data is captured on the first clock edge transition."]
    #[inline(always)]
    pub fn is_first(&self) -> bool {
        *self == Sph::First
    }
}
#[doc = "Field `SPH` writer - SCLK phase (Motorola SPI frame format only). This bit selects the clock edge that captures data and enables it to change state. It has the most impact on the first bit transmitted by either permitting or not permitting a clock transition before the first data capture clock edge."]
pub type SphW<'a, REG> = crate::BitWriter<'a, REG, Sph>;
impl<'a, REG> SphW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Data is captured on the second clock edge transition."]
    #[inline(always)]
    pub fn second(self) -> &'a mut crate::W<REG> {
        self.variant(Sph::Second)
    }
    #[doc = "Data is captured on the first clock edge transition."]
    #[inline(always)]
    pub fn first(self) -> &'a mut crate::W<REG> {
        self.variant(Sph::First)
    }
}
#[doc = "Hardware controlled chip select (CS) value. When set CS is zero till TX FIFO is empty, as in - a. CS is de-asserted b. All data bytes are transmitted c. CS is asserted\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hwcsn {
    #[doc = "1: HWCSN Enable"]
    En = 1,
    #[doc = "0: HWCSN Disable"]
    Dis = 0,
}
impl From<Hwcsn> for bool {
    #[inline(always)]
    fn from(variant: Hwcsn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HWCSN` reader - Hardware controlled chip select (CS) value. When set CS is zero till TX FIFO is empty, as in - a. CS is de-asserted b. All data bytes are transmitted c. CS is asserted"]
pub type HwcsnR = crate::BitReader<Hwcsn>;
impl HwcsnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hwcsn {
        match self.bits {
            true => Hwcsn::En,
            false => Hwcsn::Dis,
        }
    }
    #[doc = "HWCSN Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Hwcsn::En
    }
    #[doc = "HWCSN Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Hwcsn::Dis
    }
}
#[doc = "Field `HWCSN` writer - Hardware controlled chip select (CS) value. When set CS is zero till TX FIFO is empty, as in - a. CS is de-asserted b. All data bytes are transmitted c. CS is asserted"]
pub type HwcsnW<'a, REG> = crate::BitWriter<'a, REG, Hwcsn>;
impl<'a, REG> HwcsnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "HWCSN Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Hwcsn::En)
    }
    #[doc = "HWCSN Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Hwcsn::Dis)
    }
}
#[doc = "This bit is used to reset transmit and receive FIFO pointers. This bit is auto cleared once the FIFO pointer reset operation is completed.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fiforst {
    #[doc = "1: Trigger FIFO pointers reset when written to 1."]
    RstTrig = 1,
    #[doc = "0: FIFO pointers reset completed when 0 is read"]
    RstDone = 0,
}
impl From<Fiforst> for bool {
    #[inline(always)]
    fn from(variant: Fiforst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFORST` reader - This bit is used to reset transmit and receive FIFO pointers. This bit is auto cleared once the FIFO pointer reset operation is completed."]
pub type FiforstR = crate::BitReader<Fiforst>;
impl FiforstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fiforst {
        match self.bits {
            true => Fiforst::RstTrig,
            false => Fiforst::RstDone,
        }
    }
    #[doc = "Trigger FIFO pointers reset when written to 1."]
    #[inline(always)]
    pub fn is_rst_trig(&self) -> bool {
        *self == Fiforst::RstTrig
    }
    #[doc = "FIFO pointers reset completed when 0 is read"]
    #[inline(always)]
    pub fn is_rst_done(&self) -> bool {
        *self == Fiforst::RstDone
    }
}
#[doc = "Field `FIFORST` writer - This bit is used to reset transmit and receive FIFO pointers. This bit is auto cleared once the FIFO pointer reset operation is completed."]
pub type FiforstW<'a, REG> = crate::BitWriter<'a, REG, Fiforst>;
impl<'a, REG> FiforstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger FIFO pointers reset when written to 1."]
    #[inline(always)]
    pub fn rst_trig(self) -> &'a mut crate::W<REG> {
        self.variant(Fiforst::RstTrig)
    }
    #[doc = "FIFO pointers reset completed when 0 is read"]
    #[inline(always)]
    pub fn rst_done(self) -> &'a mut crate::W<REG> {
        self.variant(Fiforst::RstDone)
    }
}
#[doc = "Clear shift register counter on CS inactive. This bit is relevant only in the peripheral mode, when CTL1.MS=0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Csclr {
    #[doc = "1: Enable automatic clear of shift register when CS goes inactive."]
    En = 1,
    #[doc = "0: Disable automatic clear of shift register when CS goes inactive."]
    Dis = 0,
}
impl From<Csclr> for bool {
    #[inline(always)]
    fn from(variant: Csclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CSCLR` reader - Clear shift register counter on CS inactive. This bit is relevant only in the peripheral mode, when CTL1.MS=0."]
pub type CsclrR = crate::BitReader<Csclr>;
impl CsclrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Csclr {
        match self.bits {
            true => Csclr::En,
            false => Csclr::Dis,
        }
    }
    #[doc = "Enable automatic clear of shift register when CS goes inactive."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Csclr::En
    }
    #[doc = "Disable automatic clear of shift register when CS goes inactive."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Csclr::Dis
    }
}
#[doc = "Field `CSCLR` writer - Clear shift register counter on CS inactive. This bit is relevant only in the peripheral mode, when CTL1.MS=0."]
pub type CsclrW<'a, REG> = crate::BitWriter<'a, REG, Csclr>;
impl<'a, REG> CsclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable automatic clear of shift register when CS goes inactive."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Csclr::En)
    }
    #[doc = "Disable automatic clear of shift register when CS goes inactive."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Csclr::Dis)
    }
}
#[doc = "CRC16 Endianness\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crcend {
    #[doc = "1: Auto-insertion of CRC16 is least-significant byte first"]
    CrcEndLsb = 1,
    #[doc = "0: Auto-insertion of CRC16 is most-significant byte first"]
    CrcEndMsb = 0,
}
impl From<Crcend> for bool {
    #[inline(always)]
    fn from(variant: Crcend) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CRCEND` reader - CRC16 Endianness"]
pub type CrcendR = crate::BitReader<Crcend>;
impl CrcendR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Crcend {
        match self.bits {
            true => Crcend::CrcEndLsb,
            false => Crcend::CrcEndMsb,
        }
    }
    #[doc = "Auto-insertion of CRC16 is least-significant byte first"]
    #[inline(always)]
    pub fn is_crc_end_lsb(&self) -> bool {
        *self == Crcend::CrcEndLsb
    }
    #[doc = "Auto-insertion of CRC16 is most-significant byte first"]
    #[inline(always)]
    pub fn is_crc_end_msb(&self) -> bool {
        *self == Crcend::CrcEndMsb
    }
}
#[doc = "Field `CRCEND` writer - CRC16 Endianness"]
pub type CrcendW<'a, REG> = crate::BitWriter<'a, REG, Crcend>;
impl<'a, REG> CrcendW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Auto-insertion of CRC16 is least-significant byte first"]
    #[inline(always)]
    pub fn crc_end_lsb(self) -> &'a mut crate::W<REG> {
        self.variant(Crcend::CrcEndLsb)
    }
    #[doc = "Auto-insertion of CRC16 is most-significant byte first"]
    #[inline(always)]
    pub fn crc_end_msb(self) -> &'a mut crate::W<REG> {
        self.variant(Crcend::CrcEndMsb)
    }
}
#[doc = "Auto insert CRC\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Autocrc {
    #[doc = "1: Insert CRC into TXFIFO upon TXFIFO underflow"]
    En = 1,
    #[doc = "0: Do not insert CRC into TXFIFO upon TXFIFO underflow"]
    Dis = 0,
}
impl From<Autocrc> for bool {
    #[inline(always)]
    fn from(variant: Autocrc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUTOCRC` reader - Auto insert CRC"]
pub type AutocrcR = crate::BitReader<Autocrc>;
impl AutocrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Autocrc {
        match self.bits {
            true => Autocrc::En,
            false => Autocrc::Dis,
        }
    }
    #[doc = "Insert CRC into TXFIFO upon TXFIFO underflow"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Autocrc::En
    }
    #[doc = "Do not insert CRC into TXFIFO upon TXFIFO underflow"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Autocrc::Dis
    }
}
#[doc = "Field `AUTOCRC` writer - Auto insert CRC"]
pub type AutocrcW<'a, REG> = crate::BitWriter<'a, REG, Autocrc>;
impl<'a, REG> AutocrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Insert CRC into TXFIFO upon TXFIFO underflow"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Autocrc::En)
    }
    #[doc = "Do not insert CRC into TXFIFO upon TXFIFO underflow"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Autocrc::Dis)
    }
}
#[doc = "CRC polynomial selection.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crcpoly {
    #[doc = "1: Selects 16-bit CCITT CRC polynomial"]
    Size16bit = 1,
    #[doc = "0: Selects 8-bit CCITT CRC polynomial"]
    Size8bit = 0,
}
impl From<Crcpoly> for bool {
    #[inline(always)]
    fn from(variant: Crcpoly) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CRCPOLY` reader - CRC polynomial selection."]
pub type CrcpolyR = crate::BitReader<Crcpoly>;
impl CrcpolyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Crcpoly {
        match self.bits {
            true => Crcpoly::Size16bit,
            false => Crcpoly::Size8bit,
        }
    }
    #[doc = "Selects 16-bit CCITT CRC polynomial"]
    #[inline(always)]
    pub fn is_size16bit(&self) -> bool {
        *self == Crcpoly::Size16bit
    }
    #[doc = "Selects 8-bit CCITT CRC polynomial"]
    #[inline(always)]
    pub fn is_size8bit(&self) -> bool {
        *self == Crcpoly::Size8bit
    }
}
#[doc = "Field `CRCPOLY` writer - CRC polynomial selection."]
pub type CrcpolyW<'a, REG> = crate::BitWriter<'a, REG, Crcpoly>;
impl<'a, REG> CrcpolyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Selects 16-bit CCITT CRC polynomial"]
    #[inline(always)]
    pub fn size16bit(self) -> &'a mut crate::W<REG> {
        self.variant(Crcpoly::Size16bit)
    }
    #[doc = "Selects 8-bit CCITT CRC polynomial"]
    #[inline(always)]
    pub fn size8bit(self) -> &'a mut crate::W<REG> {
        self.variant(Crcpoly::Size8bit)
    }
}
#[doc = "General purpose CRC enable. This bit enables transmit side CRC unit for general purpose use by software when SPI is disabled (CTL1.EN = 0). This bit must be 0 when SPI is enabled.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpcrcen {
    #[doc = "1: Transmit side CRC unit is available for general purpose software use"]
    En = 1,
    #[doc = "0: Transmit side CRC unit is not available for general purpose software use"]
    Dis = 0,
}
impl From<Gpcrcen> for bool {
    #[inline(always)]
    fn from(variant: Gpcrcen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPCRCEN` reader - General purpose CRC enable. This bit enables transmit side CRC unit for general purpose use by software when SPI is disabled (CTL1.EN = 0). This bit must be 0 when SPI is enabled."]
pub type GpcrcenR = crate::BitReader<Gpcrcen>;
impl GpcrcenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpcrcen {
        match self.bits {
            true => Gpcrcen::En,
            false => Gpcrcen::Dis,
        }
    }
    #[doc = "Transmit side CRC unit is available for general purpose software use"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpcrcen::En
    }
    #[doc = "Transmit side CRC unit is not available for general purpose software use"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpcrcen::Dis
    }
}
#[doc = "Field `GPCRCEN` writer - General purpose CRC enable. This bit enables transmit side CRC unit for general purpose use by software when SPI is disabled (CTL1.EN = 0). This bit must be 0 when SPI is enabled."]
pub type GpcrcenW<'a, REG> = crate::BitWriter<'a, REG, Gpcrcen>;
impl<'a, REG> GpcrcenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Transmit side CRC unit is available for general purpose software use"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpcrcen::En)
    }
    #[doc = "Transmit side CRC unit is not available for general purpose software use"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpcrcen::Dis)
    }
}
#[doc = "The Idle value of POCI - when TXFIFO is empty and before data is written into TXFIFO - can be controlled by this field.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idlepoci {
    #[doc = "1: POCI outputs idle value of '1'"]
    IdleOne = 1,
    #[doc = "0: POCI output idle value of '0'"]
    IdleZero = 0,
}
impl From<Idlepoci> for bool {
    #[inline(always)]
    fn from(variant: Idlepoci) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IDLEPOCI` reader - The Idle value of POCI - when TXFIFO is empty and before data is written into TXFIFO - can be controlled by this field."]
pub type IdlepociR = crate::BitReader<Idlepoci>;
impl IdlepociR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Idlepoci {
        match self.bits {
            true => Idlepoci::IdleOne,
            false => Idlepoci::IdleZero,
        }
    }
    #[doc = "POCI outputs idle value of '1'"]
    #[inline(always)]
    pub fn is_idle_one(&self) -> bool {
        *self == Idlepoci::IdleOne
    }
    #[doc = "POCI output idle value of '0'"]
    #[inline(always)]
    pub fn is_idle_zero(&self) -> bool {
        *self == Idlepoci::IdleZero
    }
}
#[doc = "Field `IDLEPOCI` writer - The Idle value of POCI - when TXFIFO is empty and before data is written into TXFIFO - can be controlled by this field."]
pub type IdlepociW<'a, REG> = crate::BitWriter<'a, REG, Idlepoci>;
impl<'a, REG> IdlepociW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "POCI outputs idle value of '1'"]
    #[inline(always)]
    pub fn idle_one(self) -> &'a mut crate::W<REG> {
        self.variant(Idlepoci::IdleOne)
    }
    #[doc = "POCI output idle value of '0'"]
    #[inline(always)]
    pub fn idle_zero(self) -> &'a mut crate::W<REG> {
        self.variant(Idlepoci::IdleZero)
    }
}
impl R {
    #[doc = "Bits 0:3 - Data size select. The applicable DSS values for controller mode operation are 0x3 to 0xF and for peripheral mode operation are 0x6 to 0xF. DSS values 0x0 to 0x2 are reserved and must not be used."]
    #[inline(always)]
    pub fn dss(&self) -> DssR {
        DssR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 5:6 - Frame format select"]
    #[inline(always)]
    pub fn frf(&self) -> FrfR {
        FrfR::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 8 - SCLK polarity (Motorola SPI frame format only)."]
    #[inline(always)]
    pub fn spo(&self) -> SpoR {
        SpoR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - SCLK phase (Motorola SPI frame format only). This bit selects the clock edge that captures data and enables it to change state. It has the most impact on the first bit transmitted by either permitting or not permitting a clock transition before the first data capture clock edge."]
    #[inline(always)]
    pub fn sph(&self) -> SphR {
        SphR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Hardware controlled chip select (CS) value. When set CS is zero till TX FIFO is empty, as in - a. CS is de-asserted b. All data bytes are transmitted c. CS is asserted"]
    #[inline(always)]
    pub fn hwcsn(&self) -> HwcsnR {
        HwcsnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - This bit is used to reset transmit and receive FIFO pointers. This bit is auto cleared once the FIFO pointer reset operation is completed."]
    #[inline(always)]
    pub fn fiforst(&self) -> FiforstR {
        FiforstR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Clear shift register counter on CS inactive. This bit is relevant only in the peripheral mode, when CTL1.MS=0."]
    #[inline(always)]
    pub fn csclr(&self) -> CsclrR {
        CsclrR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - CRC16 Endianness"]
    #[inline(always)]
    pub fn crcend(&self) -> CrcendR {
        CrcendR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Auto insert CRC"]
    #[inline(always)]
    pub fn autocrc(&self) -> AutocrcR {
        AutocrcR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - CRC polynomial selection."]
    #[inline(always)]
    pub fn crcpoly(&self) -> CrcpolyR {
        CrcpolyR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - General purpose CRC enable. This bit enables transmit side CRC unit for general purpose use by software when SPI is disabled (CTL1.EN = 0). This bit must be 0 when SPI is enabled."]
    #[inline(always)]
    pub fn gpcrcen(&self) -> GpcrcenR {
        GpcrcenR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - The Idle value of POCI - when TXFIFO is empty and before data is written into TXFIFO - can be controlled by this field."]
    #[inline(always)]
    pub fn idlepoci(&self) -> IdlepociR {
        IdlepociR::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - Data size select. The applicable DSS values for controller mode operation are 0x3 to 0xF and for peripheral mode operation are 0x6 to 0xF. DSS values 0x0 to 0x2 are reserved and must not be used."]
    #[inline(always)]
    #[must_use]
    pub fn dss(&mut self) -> DssW<Ctl0Spec> {
        DssW::new(self, 0)
    }
    #[doc = "Bits 5:6 - Frame format select"]
    #[inline(always)]
    #[must_use]
    pub fn frf(&mut self) -> FrfW<Ctl0Spec> {
        FrfW::new(self, 5)
    }
    #[doc = "Bit 8 - SCLK polarity (Motorola SPI frame format only)."]
    #[inline(always)]
    #[must_use]
    pub fn spo(&mut self) -> SpoW<Ctl0Spec> {
        SpoW::new(self, 8)
    }
    #[doc = "Bit 9 - SCLK phase (Motorola SPI frame format only). This bit selects the clock edge that captures data and enables it to change state. It has the most impact on the first bit transmitted by either permitting or not permitting a clock transition before the first data capture clock edge."]
    #[inline(always)]
    #[must_use]
    pub fn sph(&mut self) -> SphW<Ctl0Spec> {
        SphW::new(self, 9)
    }
    #[doc = "Bit 10 - Hardware controlled chip select (CS) value. When set CS is zero till TX FIFO is empty, as in - a. CS is de-asserted b. All data bytes are transmitted c. CS is asserted"]
    #[inline(always)]
    #[must_use]
    pub fn hwcsn(&mut self) -> HwcsnW<Ctl0Spec> {
        HwcsnW::new(self, 10)
    }
    #[doc = "Bit 11 - This bit is used to reset transmit and receive FIFO pointers. This bit is auto cleared once the FIFO pointer reset operation is completed."]
    #[inline(always)]
    #[must_use]
    pub fn fiforst(&mut self) -> FiforstW<Ctl0Spec> {
        FiforstW::new(self, 11)
    }
    #[doc = "Bit 12 - Clear shift register counter on CS inactive. This bit is relevant only in the peripheral mode, when CTL1.MS=0."]
    #[inline(always)]
    #[must_use]
    pub fn csclr(&mut self) -> CsclrW<Ctl0Spec> {
        CsclrW::new(self, 12)
    }
    #[doc = "Bit 13 - CRC16 Endianness"]
    #[inline(always)]
    #[must_use]
    pub fn crcend(&mut self) -> CrcendW<Ctl0Spec> {
        CrcendW::new(self, 13)
    }
    #[doc = "Bit 14 - Auto insert CRC"]
    #[inline(always)]
    #[must_use]
    pub fn autocrc(&mut self) -> AutocrcW<Ctl0Spec> {
        AutocrcW::new(self, 14)
    }
    #[doc = "Bit 15 - CRC polynomial selection."]
    #[inline(always)]
    #[must_use]
    pub fn crcpoly(&mut self) -> CrcpolyW<Ctl0Spec> {
        CrcpolyW::new(self, 15)
    }
    #[doc = "Bit 16 - General purpose CRC enable. This bit enables transmit side CRC unit for general purpose use by software when SPI is disabled (CTL1.EN = 0). This bit must be 0 when SPI is enabled."]
    #[inline(always)]
    #[must_use]
    pub fn gpcrcen(&mut self) -> GpcrcenW<Ctl0Spec> {
        GpcrcenW::new(self, 16)
    }
    #[doc = "Bit 17 - The Idle value of POCI - when TXFIFO is empty and before data is written into TXFIFO - can be controlled by this field."]
    #[inline(always)]
    #[must_use]
    pub fn idlepoci(&mut self) -> IdlepociW<Ctl0Spec> {
        IdlepociW::new(self, 17)
    }
}
#[doc = "SPI control register 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctl0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctl0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl0Spec;
impl crate::RegisterSpec for Ctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl0::R`](R) reader structure"]
impl crate::Readable for Ctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl0::W`](W) writer structure"]
impl crate::Writable for Ctl0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CTL0 to value 0"]
impl crate::Resettable for Ctl0Spec {
    const RESET_VALUE: u32 = 0;
}
