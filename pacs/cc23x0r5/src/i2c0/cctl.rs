#[doc = "Register `CCTL` reader"]
pub type R = crate::R<CctlSpec>;
#[doc = "Register `CCTL` writer"]
pub type W = crate::W<CctlSpec>;
#[doc = "This field is to set the controller enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    #[doc = "1: The controller is enabled to transmit or receive data"]
    En = 1,
    #[doc = "0: The controller is disabled."]
    Dis = 0,
}
impl From<Run> for bool {
    #[inline(always)]
    fn from(variant: Run) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RUN` writer - This field is to set the controller enable."]
pub type RunW<'a, REG> = crate::BitWriter<'a, REG, Run>;
impl<'a, REG> RunW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The controller is enabled to transmit or receive data"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Run::En)
    }
    #[doc = "The controller is disabled."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Run::Dis)
    }
}
#[doc = "This field is to set start or repeated start condition.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    #[doc = "1: The controller generates the start condition."]
    En = 1,
    #[doc = "0: The controller does not generate the start condition"]
    Dis = 0,
}
impl From<Start> for bool {
    #[inline(always)]
    fn from(variant: Start) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `START` writer - This field is to set start or repeated start condition."]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG, Start>;
impl<'a, REG> StartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The controller generates the start condition."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Start::En)
    }
    #[doc = "The controller does not generate the start condition"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Start::Dis)
    }
}
#[doc = "This field is to set stop condition . Note: This bit-field determines if the cycle stops at the end of the data cycle or continues on to a repeated start condition.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    #[doc = "1: The controller generates the stop condition"]
    En = 1,
    #[doc = "0: The controller does not generate the stop condition"]
    Dis = 0,
}
impl From<Stop> for bool {
    #[inline(always)]
    fn from(variant: Stop) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STOP` writer - This field is to set stop condition . Note: This bit-field determines if the cycle stops at the end of the data cycle or continues on to a repeated start condition."]
pub type StopW<'a, REG> = crate::BitWriter<'a, REG, Stop>;
impl<'a, REG> StopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The controller generates the stop condition"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Stop::En)
    }
    #[doc = "The controller does not generate the stop condition"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Stop::Dis)
    }
}
#[doc = "This field is to enable the data acknowledge. Note:This bit-field must be cleared when the I2C bus controller requires no further data to be transmitted from the target transmitter.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ack {
    #[doc = "1: The received data byte is acknowledged automatically by the controller"]
    En = 1,
    #[doc = "0: The received data byte is not acknowledged automatically by the controller"]
    Dis = 0,
}
impl From<Ack> for bool {
    #[inline(always)]
    fn from(variant: Ack) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACK` writer - This field is to enable the data acknowledge. Note:This bit-field must be cleared when the I2C bus controller requires no further data to be transmitted from the target transmitter."]
pub type AckW<'a, REG> = crate::BitWriter<'a, REG, Ack>;
impl<'a, REG> AckW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The received data byte is acknowledged automatically by the controller"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ack::En)
    }
    #[doc = "The received data byte is not acknowledged automatically by the controller"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ack::Dis)
    }
}
impl W {
    #[doc = "Bit 0 - This field is to set the controller enable."]
    #[inline(always)]
    pub fn run(&mut self) -> RunW<'_, CctlSpec> {
        RunW::new(self, 0)
    }
    #[doc = "Bit 1 - This field is to set start or repeated start condition."]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, CctlSpec> {
        StartW::new(self, 1)
    }
    #[doc = "Bit 2 - This field is to set stop condition . Note: This bit-field determines if the cycle stops at the end of the data cycle or continues on to a repeated start condition."]
    #[inline(always)]
    pub fn stop(&mut self) -> StopW<'_, CctlSpec> {
        StopW::new(self, 2)
    }
    #[doc = "Bit 3 - This field is to enable the data acknowledge. Note:This bit-field must be cleared when the I2C bus controller requires no further data to be transmitted from the target transmitter."]
    #[inline(always)]
    pub fn ack(&mut self) -> AckW<'_, CctlSpec> {
        AckW::new(self, 3)
    }
}
#[doc = "Controller control This register functions as a controller control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CctlSpec;
impl crate::RegisterSpec for CctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cctl::R`](R) reader structure"]
impl crate::Readable for CctlSpec {}
#[doc = "`write(|w| ..)` method takes [`cctl::W`](W) writer structure"]
impl crate::Writable for CctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCTL to value 0"]
impl crate::Resettable for CctlSpec {}
