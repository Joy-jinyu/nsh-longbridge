import { mount, signal, Text, View } from "nsh";
import { Tabs, TabsList, TabsTrigger } from "nsh-longbridge";

function App() {
  const queue = signal("pending");
  const queues = [
    { value: "pending", label: "Pending", count: "128" },
    { value: "today", label: "Resolved today", count: "56" },
    { value: "overdue", label: "Overdue", count: "3" },
  ];
  return (
    <View class="w-full max-w-[560px] gap-3 self-center">
      <Tabs value={queue()} onChange={(e) => queue.set(e.value)}>
        <TabsList testID="metric" variant="metric" accessibilityLabel="Queues">
          {queues.map((q) => (
            <TabsTrigger testID={q.value} value={q.value} count={q.count}>
              <Text>{q.label}</Text>
            </TabsTrigger>
          ))}
        </TabsList>
      </Tabs>
    </View>
  );
}

mount(App);
