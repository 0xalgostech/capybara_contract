import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CapybaraContract } from "../target/types/capybara_contract";
import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import { getAssociatedTokenAddressSync } from "@solana/spl-token";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";

describe("capybara_contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.AnchorProvider.env();
  const connection = provider.connection;
  const program = anchor.workspace
    .CapybaraContract as Program<CapybaraContract>;
  const creatorWallet = provider.wallet;

  const capyTokenMint = new PublicKey(
    "GgE14zkUVi1qeqoEQWZRL6MYf8oqDzfD2c7dgDzagef3"
  );
  const [globalAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("global-account")],
    program.programId
  );
  const [vaultTokenAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("token-vault")],
    program.programId
  );
  const senderTokenAccount = getAssociatedTokenAddressSync(
    capyTokenMint,
    creatorWallet.publicKey
  );
  console.log("initializerAccount", creatorWallet.publicKey.toBase58());
  console.log("globalAccount", globalAccount.toBase58());
  console.log("vaultTokenAccount", vaultTokenAccount.toBase58());
  console.log("programid", program.programId.toBase58());
  it("Deposit token", async () => {
    // Add your test here.
    const tx = await program.methods
      .depositTokenOwner(new anchor.BN("10000000000000"))
      .accountsPartial({
        crayTokenMint: capyTokenMint,
        globalAccount: globalAccount,
        signer: creatorWallet.publicKey,
        senderTokenAccount: senderTokenAccount,
        vaultTokenAccount: vaultTokenAccount,
      })
      .rpc();
    // tx.sign(creatorWallet);
    // const latestBlockhash = await connection.getLatestBlockhash();
    // tx.recentBlockhash = latestBlockhash.blockhash;
    // tx.feePayer = creatorWallet.publicKey;
    // const txHash = await connection.sendRawTransaction(tx.serialize());
    console.log("Your transaction signature", tx);
  });
});
