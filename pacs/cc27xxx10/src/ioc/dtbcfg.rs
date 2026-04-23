#[doc = "Register `DTBCFG` reader"]
pub type R = crate::R<DtbcfgSpec>;
#[doc = "Register `DTBCFG` writer"]
pub type W = crate::W<DtbcfgSpec>;
#[doc = "SVT DTB Mux selection\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Svtsel {
    #[doc = "18: VIMS IP"]
    Vims = 18,
    #[doc = "17: Instance 1 of UART IP"]
    Uart1 = 17,
    #[doc = "16: Instance 0 of UART IP"]
    Uart0 = 16,
    #[doc = "15: System timer IP"]
    Systimer = 15,
    #[doc = "14: SVT Event IP"]
    Evtsvt = 14,
    #[doc = "13: SRAM IP"]
    Sram = 13,
    #[doc = "12: SPI IP"]
    Spi = 12,
    #[doc = "11: FLASH(NVM) IP"]
    Nvmnw = 11,
    #[doc = "10: LRF IP"]
    Lrfbledig = 10,
    #[doc = "9: LGPT IP"]
    Lgpt = 9,
    #[doc = "8: AES IP"]
    Aes = 8,
    #[doc = "7: I2C IP"]
    I2c = 7,
    #[doc = "6: GPIO IP"]
    Gpio = 6,
    #[doc = "5: DMA IP"]
    Dma = 5,
    #[doc = "4: CPU subsystem IP"]
    Cpuss = 4,
    #[doc = "3: Clock controller IP"]
    Clkctrl = 3,
    #[doc = "2: BUS IP"]
    Bus = 2,
    #[doc = "1: ADC IP"]
    Adc = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Svtsel> for u8 {
    #[inline(always)]
    fn from(variant: Svtsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Svtsel {
    type Ux = u8;
}
impl crate::IsEnum for Svtsel {}
#[doc = "Field `SVTSEL` reader - SVT DTB Mux selection"]
pub type SvtselR = crate::FieldReader<Svtsel>;
impl SvtselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Svtsel> {
        match self.bits {
            18 => Some(Svtsel::Vims),
            17 => Some(Svtsel::Uart1),
            16 => Some(Svtsel::Uart0),
            15 => Some(Svtsel::Systimer),
            14 => Some(Svtsel::Evtsvt),
            13 => Some(Svtsel::Sram),
            12 => Some(Svtsel::Spi),
            11 => Some(Svtsel::Nvmnw),
            10 => Some(Svtsel::Lrfbledig),
            9 => Some(Svtsel::Lgpt),
            8 => Some(Svtsel::Aes),
            7 => Some(Svtsel::I2c),
            6 => Some(Svtsel::Gpio),
            5 => Some(Svtsel::Dma),
            4 => Some(Svtsel::Cpuss),
            3 => Some(Svtsel::Clkctrl),
            2 => Some(Svtsel::Bus),
            1 => Some(Svtsel::Adc),
            0 => Some(Svtsel::Dis),
            _ => None,
        }
    }
    #[doc = "VIMS IP"]
    #[inline(always)]
    pub fn is_vims(&self) -> bool {
        *self == Svtsel::Vims
    }
    #[doc = "Instance 1 of UART IP"]
    #[inline(always)]
    pub fn is_uart1(&self) -> bool {
        *self == Svtsel::Uart1
    }
    #[doc = "Instance 0 of UART IP"]
    #[inline(always)]
    pub fn is_uart0(&self) -> bool {
        *self == Svtsel::Uart0
    }
    #[doc = "System timer IP"]
    #[inline(always)]
    pub fn is_systimer(&self) -> bool {
        *self == Svtsel::Systimer
    }
    #[doc = "SVT Event IP"]
    #[inline(always)]
    pub fn is_evtsvt(&self) -> bool {
        *self == Svtsel::Evtsvt
    }
    #[doc = "SRAM IP"]
    #[inline(always)]
    pub fn is_sram(&self) -> bool {
        *self == Svtsel::Sram
    }
    #[doc = "SPI IP"]
    #[inline(always)]
    pub fn is_spi(&self) -> bool {
        *self == Svtsel::Spi
    }
    #[doc = "FLASH(NVM) IP"]
    #[inline(always)]
    pub fn is_nvmnw(&self) -> bool {
        *self == Svtsel::Nvmnw
    }
    #[doc = "LRF IP"]
    #[inline(always)]
    pub fn is_lrfbledig(&self) -> bool {
        *self == Svtsel::Lrfbledig
    }
    #[doc = "LGPT IP"]
    #[inline(always)]
    pub fn is_lgpt(&self) -> bool {
        *self == Svtsel::Lgpt
    }
    #[doc = "AES IP"]
    #[inline(always)]
    pub fn is_aes(&self) -> bool {
        *self == Svtsel::Aes
    }
    #[doc = "I2C IP"]
    #[inline(always)]
    pub fn is_i2c(&self) -> bool {
        *self == Svtsel::I2c
    }
    #[doc = "GPIO IP"]
    #[inline(always)]
    pub fn is_gpio(&self) -> bool {
        *self == Svtsel::Gpio
    }
    #[doc = "DMA IP"]
    #[inline(always)]
    pub fn is_dma(&self) -> bool {
        *self == Svtsel::Dma
    }
    #[doc = "CPU subsystem IP"]
    #[inline(always)]
    pub fn is_cpuss(&self) -> bool {
        *self == Svtsel::Cpuss
    }
    #[doc = "Clock controller IP"]
    #[inline(always)]
    pub fn is_clkctrl(&self) -> bool {
        *self == Svtsel::Clkctrl
    }
    #[doc = "BUS IP"]
    #[inline(always)]
    pub fn is_bus(&self) -> bool {
        *self == Svtsel::Bus
    }
    #[doc = "ADC IP"]
    #[inline(always)]
    pub fn is_adc(&self) -> bool {
        *self == Svtsel::Adc
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Svtsel::Dis
    }
}
#[doc = "Field `SVTSEL` writer - SVT DTB Mux selection"]
pub type SvtselW<'a, REG> = crate::FieldWriter<'a, REG, 5, Svtsel>;
impl<'a, REG> SvtselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "VIMS IP"]
    #[inline(always)]
    pub fn vims(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Vims)
    }
    #[doc = "Instance 1 of UART IP"]
    #[inline(always)]
    pub fn uart1(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Uart1)
    }
    #[doc = "Instance 0 of UART IP"]
    #[inline(always)]
    pub fn uart0(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Uart0)
    }
    #[doc = "System timer IP"]
    #[inline(always)]
    pub fn systimer(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Systimer)
    }
    #[doc = "SVT Event IP"]
    #[inline(always)]
    pub fn evtsvt(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Evtsvt)
    }
    #[doc = "SRAM IP"]
    #[inline(always)]
    pub fn sram(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Sram)
    }
    #[doc = "SPI IP"]
    #[inline(always)]
    pub fn spi(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Spi)
    }
    #[doc = "FLASH(NVM) IP"]
    #[inline(always)]
    pub fn nvmnw(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Nvmnw)
    }
    #[doc = "LRF IP"]
    #[inline(always)]
    pub fn lrfbledig(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Lrfbledig)
    }
    #[doc = "LGPT IP"]
    #[inline(always)]
    pub fn lgpt(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Lgpt)
    }
    #[doc = "AES IP"]
    #[inline(always)]
    pub fn aes(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Aes)
    }
    #[doc = "I2C IP"]
    #[inline(always)]
    pub fn i2c(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::I2c)
    }
    #[doc = "GPIO IP"]
    #[inline(always)]
    pub fn gpio(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Gpio)
    }
    #[doc = "DMA IP"]
    #[inline(always)]
    pub fn dma(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Dma)
    }
    #[doc = "CPU subsystem IP"]
    #[inline(always)]
    pub fn cpuss(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Cpuss)
    }
    #[doc = "Clock controller IP"]
    #[inline(always)]
    pub fn clkctrl(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Clkctrl)
    }
    #[doc = "BUS IP"]
    #[inline(always)]
    pub fn bus(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Bus)
    }
    #[doc = "ADC IP"]
    #[inline(always)]
    pub fn adc(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Adc)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Svtsel::Dis)
    }
}
#[doc = "ULL DTB Mux selection\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ullsel {
    #[doc = "9: SYS0 IP"]
    Sys0 = 9,
    #[doc = "8: Debug subsystem IP"]
    Debugss = 8,
    #[doc = "7: PMU digital IP"]
    Pmudig = 7,
    #[doc = "6: IO controller IP"]
    Ioc = 6,
    #[doc = "5: RTC IP"]
    Rtc = 5,
    #[doc = "4: PMUDLC IP"]
    Pmu = 4,
    #[doc = "3: PM controller IP"]
    Pmctl = 3,
    #[doc = "2: ULL Event IP"]
    Evtull = 2,
    #[doc = "1: CKMDIG IP"]
    Ckmdig = 1,
    #[doc = "0: SVT IPs"]
    Svtip = 0,
}
impl From<Ullsel> for u8 {
    #[inline(always)]
    fn from(variant: Ullsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ullsel {
    type Ux = u8;
}
impl crate::IsEnum for Ullsel {}
#[doc = "Field `ULLSEL` reader - ULL DTB Mux selection"]
pub type UllselR = crate::FieldReader<Ullsel>;
impl UllselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ullsel> {
        match self.bits {
            9 => Some(Ullsel::Sys0),
            8 => Some(Ullsel::Debugss),
            7 => Some(Ullsel::Pmudig),
            6 => Some(Ullsel::Ioc),
            5 => Some(Ullsel::Rtc),
            4 => Some(Ullsel::Pmu),
            3 => Some(Ullsel::Pmctl),
            2 => Some(Ullsel::Evtull),
            1 => Some(Ullsel::Ckmdig),
            0 => Some(Ullsel::Svtip),
            _ => None,
        }
    }
    #[doc = "SYS0 IP"]
    #[inline(always)]
    pub fn is_sys0(&self) -> bool {
        *self == Ullsel::Sys0
    }
    #[doc = "Debug subsystem IP"]
    #[inline(always)]
    pub fn is_debugss(&self) -> bool {
        *self == Ullsel::Debugss
    }
    #[doc = "PMU digital IP"]
    #[inline(always)]
    pub fn is_pmudig(&self) -> bool {
        *self == Ullsel::Pmudig
    }
    #[doc = "IO controller IP"]
    #[inline(always)]
    pub fn is_ioc(&self) -> bool {
        *self == Ullsel::Ioc
    }
    #[doc = "RTC IP"]
    #[inline(always)]
    pub fn is_rtc(&self) -> bool {
        *self == Ullsel::Rtc
    }
    #[doc = "PMUDLC IP"]
    #[inline(always)]
    pub fn is_pmu(&self) -> bool {
        *self == Ullsel::Pmu
    }
    #[doc = "PM controller IP"]
    #[inline(always)]
    pub fn is_pmctl(&self) -> bool {
        *self == Ullsel::Pmctl
    }
    #[doc = "ULL Event IP"]
    #[inline(always)]
    pub fn is_evtull(&self) -> bool {
        *self == Ullsel::Evtull
    }
    #[doc = "CKMDIG IP"]
    #[inline(always)]
    pub fn is_ckmdig(&self) -> bool {
        *self == Ullsel::Ckmdig
    }
    #[doc = "SVT IPs"]
    #[inline(always)]
    pub fn is_svtip(&self) -> bool {
        *self == Ullsel::Svtip
    }
}
#[doc = "Field `ULLSEL` writer - ULL DTB Mux selection"]
pub type UllselW<'a, REG> = crate::FieldWriter<'a, REG, 5, Ullsel>;
impl<'a, REG> UllselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SYS0 IP"]
    #[inline(always)]
    pub fn sys0(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Sys0)
    }
    #[doc = "Debug subsystem IP"]
    #[inline(always)]
    pub fn debugss(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Debugss)
    }
    #[doc = "PMU digital IP"]
    #[inline(always)]
    pub fn pmudig(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Pmudig)
    }
    #[doc = "IO controller IP"]
    #[inline(always)]
    pub fn ioc(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Ioc)
    }
    #[doc = "RTC IP"]
    #[inline(always)]
    pub fn rtc(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Rtc)
    }
    #[doc = "PMUDLC IP"]
    #[inline(always)]
    pub fn pmu(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Pmu)
    }
    #[doc = "PM controller IP"]
    #[inline(always)]
    pub fn pmctl(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Pmctl)
    }
    #[doc = "ULL Event IP"]
    #[inline(always)]
    pub fn evtull(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Evtull)
    }
    #[doc = "CKMDIG IP"]
    #[inline(always)]
    pub fn ckmdig(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Ckmdig)
    }
    #[doc = "SVT IPs"]
    #[inline(always)]
    pub fn svtip(self) -> &'a mut crate::W<REG> {
        self.variant(Ullsel::Svtip)
    }
}
#[doc = "Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Padsel {
    #[doc = "5: DTB\\[2:0\\]
selected"]
    Dtb2to0 = 5,
    #[doc = "4: DTB\\[5:3\\]
selected"]
    Dtb5to3 = 4,
    #[doc = "3: DTB\\[8:6\\]
selected"]
    Dtb8to6 = 3,
    #[doc = "2: DTB\\[11:9\\]
selected"]
    Dtb11to9 = 2,
    #[doc = "1: DTB\\[14:12\\]
selected"]
    Dtb14to12 = 1,
    #[doc = "0: DTB\\[15:13\\]
selected"]
    Dtb15to13 = 0,
}
impl From<Padsel> for u8 {
    #[inline(always)]
    fn from(variant: Padsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Padsel {
    type Ux = u8;
}
impl crate::IsEnum for Padsel {}
#[doc = "Field `PADSEL` reader - Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13."]
pub type PadselR = crate::FieldReader<Padsel>;
impl PadselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Padsel> {
        match self.bits {
            5 => Some(Padsel::Dtb2to0),
            4 => Some(Padsel::Dtb5to3),
            3 => Some(Padsel::Dtb8to6),
            2 => Some(Padsel::Dtb11to9),
            1 => Some(Padsel::Dtb14to12),
            0 => Some(Padsel::Dtb15to13),
            _ => None,
        }
    }
    #[doc = "DTB\\[2:0\\]
selected"]
    #[inline(always)]
    pub fn is_dtb2to0(&self) -> bool {
        *self == Padsel::Dtb2to0
    }
    #[doc = "DTB\\[5:3\\]
selected"]
    #[inline(always)]
    pub fn is_dtb5to3(&self) -> bool {
        *self == Padsel::Dtb5to3
    }
    #[doc = "DTB\\[8:6\\]
selected"]
    #[inline(always)]
    pub fn is_dtb8to6(&self) -> bool {
        *self == Padsel::Dtb8to6
    }
    #[doc = "DTB\\[11:9\\]
selected"]
    #[inline(always)]
    pub fn is_dtb11to9(&self) -> bool {
        *self == Padsel::Dtb11to9
    }
    #[doc = "DTB\\[14:12\\]
selected"]
    #[inline(always)]
    pub fn is_dtb14to12(&self) -> bool {
        *self == Padsel::Dtb14to12
    }
    #[doc = "DTB\\[15:13\\]
selected"]
    #[inline(always)]
    pub fn is_dtb15to13(&self) -> bool {
        *self == Padsel::Dtb15to13
    }
}
#[doc = "Field `PADSEL` writer - Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13."]
pub type PadselW<'a, REG> = crate::FieldWriter<'a, REG, 3, Padsel>;
impl<'a, REG> PadselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "DTB\\[2:0\\]
selected"]
    #[inline(always)]
    pub fn dtb2to0(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb2to0)
    }
    #[doc = "DTB\\[5:3\\]
selected"]
    #[inline(always)]
    pub fn dtb5to3(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb5to3)
    }
    #[doc = "DTB\\[8:6\\]
selected"]
    #[inline(always)]
    pub fn dtb8to6(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb8to6)
    }
    #[doc = "DTB\\[11:9\\]
selected"]
    #[inline(always)]
    pub fn dtb11to9(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb11to9)
    }
    #[doc = "DTB\\[14:12\\]
selected"]
    #[inline(always)]
    pub fn dtb14to12(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb14to12)
    }
    #[doc = "DTB\\[15:13\\]
selected"]
    #[inline(always)]
    pub fn dtb15to13(self) -> &'a mut crate::W<REG> {
        self.variant(Padsel::Dtb15to13)
    }
}
#[doc = "This bit is used to enable the programmable divider on DTB\\[0\\].\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dtb0diven {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Dtb0diven> for bool {
    #[inline(always)]
    fn from(variant: Dtb0diven) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DTB0DIVEN` reader - This bit is used to enable the programmable divider on DTB\\[0\\]."]
pub type Dtb0divenR = crate::BitReader<Dtb0diven>;
impl Dtb0divenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtb0diven {
        match self.bits {
            true => Dtb0diven::En,
            false => Dtb0diven::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dtb0diven::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dtb0diven::Dis
    }
}
#[doc = "Field `DTB0DIVEN` writer - This bit is used to enable the programmable divider on DTB\\[0\\]."]
pub type Dtb0divenW<'a, REG> = crate::BitWriter<'a, REG, Dtb0diven>;
impl<'a, REG> Dtb0divenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0diven::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0diven::Dis)
    }
}
#[doc = "These bits are used to configure the DTB\\[0\\]
divider value.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtb0divval {
    #[doc = "3: Divide by 16"]
    Divby16 = 3,
    #[doc = "2: Divide by 8"]
    Divby8 = 2,
    #[doc = "1: Divide by 4"]
    Divby4 = 1,
    #[doc = "0: Divide by 2"]
    Divby2 = 0,
}
impl From<Dtb0divval> for u8 {
    #[inline(always)]
    fn from(variant: Dtb0divval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtb0divval {
    type Ux = u8;
}
impl crate::IsEnum for Dtb0divval {}
#[doc = "Field `DTB0DIVVAL` reader - These bits are used to configure the DTB\\[0\\]
divider value."]
pub type Dtb0divvalR = crate::FieldReader<Dtb0divval>;
impl Dtb0divvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtb0divval {
        match self.bits {
            3 => Dtb0divval::Divby16,
            2 => Dtb0divval::Divby8,
            1 => Dtb0divval::Divby4,
            0 => Dtb0divval::Divby2,
            _ => unreachable!(),
        }
    }
    #[doc = "Divide by 16"]
    #[inline(always)]
    pub fn is_divby16(&self) -> bool {
        *self == Dtb0divval::Divby16
    }
    #[doc = "Divide by 8"]
    #[inline(always)]
    pub fn is_divby8(&self) -> bool {
        *self == Dtb0divval::Divby8
    }
    #[doc = "Divide by 4"]
    #[inline(always)]
    pub fn is_divby4(&self) -> bool {
        *self == Dtb0divval::Divby4
    }
    #[doc = "Divide by 2"]
    #[inline(always)]
    pub fn is_divby2(&self) -> bool {
        *self == Dtb0divval::Divby2
    }
}
#[doc = "Field `DTB0DIVVAL` writer - These bits are used to configure the DTB\\[0\\]
divider value."]
pub type Dtb0divvalW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtb0divval, crate::Safe>;
impl<'a, REG> Dtb0divvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Divide by 16"]
    #[inline(always)]
    pub fn divby16(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0divval::Divby16)
    }
    #[doc = "Divide by 8"]
    #[inline(always)]
    pub fn divby8(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0divval::Divby8)
    }
    #[doc = "Divide by 4"]
    #[inline(always)]
    pub fn divby4(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0divval::Divby4)
    }
    #[doc = "Divide by 2"]
    #[inline(always)]
    pub fn divby2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtb0divval::Divby2)
    }
}
impl R {
    #[doc = "Bits 0:4 - SVT DTB Mux selection"]
    #[inline(always)]
    pub fn svtsel(&self) -> SvtselR {
        SvtselR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:12 - ULL DTB Mux selection"]
    #[inline(always)]
    pub fn ullsel(&self) -> UllselR {
        UllselR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:18 - Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13."]
    #[inline(always)]
    pub fn padsel(&self) -> PadselR {
        PadselR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 23 - This bit is used to enable the programmable divider on DTB\\[0\\]."]
    #[inline(always)]
    pub fn dtb0diven(&self) -> Dtb0divenR {
        Dtb0divenR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 28:29 - These bits are used to configure the DTB\\[0\\]
divider value."]
    #[inline(always)]
    pub fn dtb0divval(&self) -> Dtb0divvalR {
        Dtb0divvalR::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - SVT DTB Mux selection"]
    #[inline(always)]
    #[must_use]
    pub fn svtsel(&mut self) -> SvtselW<DtbcfgSpec> {
        SvtselW::new(self, 0)
    }
    #[doc = "Bits 8:12 - ULL DTB Mux selection"]
    #[inline(always)]
    #[must_use]
    pub fn ullsel(&mut self) -> UllselW<DtbcfgSpec> {
        UllselW::new(self, 8)
    }
    #[doc = "Bits 16:18 - Selects which 3 DTB lines out of total 16 are routed to DTB pins 15 to 13."]
    #[inline(always)]
    #[must_use]
    pub fn padsel(&mut self) -> PadselW<DtbcfgSpec> {
        PadselW::new(self, 16)
    }
    #[doc = "Bit 23 - This bit is used to enable the programmable divider on DTB\\[0\\]."]
    #[inline(always)]
    #[must_use]
    pub fn dtb0diven(&mut self) -> Dtb0divenW<DtbcfgSpec> {
        Dtb0divenW::new(self, 23)
    }
    #[doc = "Bits 28:29 - These bits are used to configure the DTB\\[0\\]
divider value."]
    #[inline(always)]
    #[must_use]
    pub fn dtb0divval(&mut self) -> Dtb0divvalW<DtbcfgSpec> {
        Dtb0divvalW::new(self, 28)
    }
}
#[doc = "DTB configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtbcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtbcfgSpec;
impl crate::RegisterSpec for DtbcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtbcfg::R`](R) reader structure"]
impl crate::Readable for DtbcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`dtbcfg::W`](W) writer structure"]
impl crate::Writable for DtbcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTBCFG to value 0"]
impl crate::Resettable for DtbcfgSpec {
    const RESET_VALUE: u32 = 0;
}
