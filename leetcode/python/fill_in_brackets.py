class Solution:
    def evaluate(self, s: str, knowledge: list[list[str]]) -> str:
        m = {k: v for k, v in knowledge}
        res = []
        i = 0
        while i < len(s):
            if s[i] != "(":
                res.append(s[i])
                i += 1
                continue
            j = i + 1
            while s[j] != ")":
                j += 1
            key = s[i + 1:j]
            mapped_key = m.get(key, "?")
            res.append(mapped_key)
            i = j + 1
        return "".join(res)


