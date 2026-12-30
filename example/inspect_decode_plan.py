import fountain_engine

# Each row lists the zero-based source symbols XORed into one received packet.
rows = [[0, 1], [1, 2], [0, 1, 2]]
bp = fountain_engine.decode_plan(k=3, rows=rows, max_inactive=0)
plan = fountain_engine.decode_plan(k=3, rows=rows, max_inactive=1)

print(bp.decoded, plan.decoded)            # False True
print(plan.consumed, plan.num_operations)  # 3 11
for step in plan.operations:
    print(step)