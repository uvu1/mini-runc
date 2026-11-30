use nlink::netlink::nftables::{self, BaseChain, Chain, Family, NatHook, Priority, Rule};
use nlink::netlink::{Connection, Nftables};
use std::{error::Error, net::Ipv4Addr};

pub fn setup(table: &str, outbound: &str) -> Result<(), Box<dyn Error>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    rt.block_on(async {
        let conn = Connection::<Nftables>::new()?;

        let chain = Chain::new(table, "postrouting")?
            .family(Family::Ip)
            .base(BaseChain::nat(NatHook::Postrouting, Priority::SrcNat));

        let rule = Rule::new(table, "postrouting")
            .family(Family::Ip)
            .match_iif("mr-host0")
            .match_saddr_v4(Ipv4Addr::new(10, 200, 0, 0), 24)
            .match_oif(outbound)
            .counter()
            .masquerade();

        conn.transaction()
            .add_table(table, Family::Ip)
            .add_chain(chain)
            .add_rule(rule)
            .commit(&conn)
            .await?;

        Ok(())
    })
}

pub fn cleanup(table: &str) -> Result<(), Box<dyn Error>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    rt.block_on(async {
        let conn = Connection::<Nftables>::new()?;

        conn.del_table(table, Family::Ip).await?;

        Ok(())
    })
}
