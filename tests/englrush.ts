import { randomBytes } from "node:crypto";
import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { Englrush } from "../target/types/englrush";
import { PublicKey } from "@solana/web3.js";
import { assert } from "chai";

const getRandomBigNumber = (size = 8) => {
  return new BN(randomBytes(size));
};

describe("englrush", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Englrush as Program<Englrush>;

  let mockTopicId: BN;
  const mockTopicName = "Books";

  beforeEach(async () => {
    mockTopicId = getRandomBigNumber();
  });

  it("Should create Topic", async () => {
    await program.methods.createTopic(mockTopicId, mockTopicName).rpc();

    const [topicAddress] = PublicKey.findProgramAddressSync(
      [Buffer.from("topic"), mockTopicId.toArrayLike(Buffer, "le", 8)],
      program.programId
    );

    const topic = await program.account.topic.fetch(topicAddress);

    assert(topic.id.eq(mockTopicId));
    assert(topic.name === mockTopicName);
    assert(topic.owner.equals(provider.wallet.publicKey));
    assert(topic.wordCount === 0);
  });

  it("Should not create Topic twice", async () => {
    await program.methods.createTopic(mockTopicId, mockTopicName).rpc();

    try {
      await program.methods.createTopic(mockTopicId, mockTopicName).rpc();
      assert.fail("Expected error was not thrown");
    } catch (error) {
      assert(
        error.message.includes("already in use"),
        "Unexpected error message"
      );
    }
  });

  it("Should update Topic", async () => {
    await program.methods.createTopic(mockTopicId, "Movies").rpc();
    await program.methods.updateTopic(mockTopicId, mockTopicName).rpc();

    const [topicAddress] = PublicKey.findProgramAddressSync(
      [Buffer.from("topic"), mockTopicId.toArrayLike(Buffer, "le", 8)],
      program.programId
    );

    const topic = await program.account.topic.fetch(topicAddress);

    assert(topic.name === mockTopicName);
  });

  it("Should delete Topic", async () => {
    await program.methods.createTopic(mockTopicId, mockTopicName).rpc();
    await program.methods.deleteTopic(mockTopicId).rpc();

    const [topicAddress] = PublicKey.findProgramAddressSync(
      [Buffer.from("topic"), mockTopicId.toArrayLike(Buffer, "le", 8)],
      program.programId
    );

    try {
      await program.account.topic.fetch(topicAddress);
      assert.fail("Expected error was not thrown");
    } catch (error) {
      assert(
        error.message.includes("Account does not exist"),
        "Unexpected error message"
      );
    }
  });
});
