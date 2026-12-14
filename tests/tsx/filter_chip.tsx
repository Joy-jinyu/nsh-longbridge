// A menu filter that can be cleared without opening the choices.
import { mount, signal, Text, View } from "nsh";
import { DropdownMenu, DropdownMenuItem, FilterChip } from "nsh-longbridge";

function App() {
  const status = signal<string | null>("Open");
  const presses = signal(0);
  return (
    <View class="items-start p-8">
      <DropdownMenu
        trigger={
          <FilterChip
            label="Status"
            valueText={status()}
            clearButtonAccessibilityLabel="Clear status"
            onClear={() => status.set(null)}
            onPress={() => presses.set(presses() + 1)}
          />
        }
      >
        <DropdownMenuItem onSelect={() => status.set("Closed")}>
          <Text>Closed</Text>
        </DropdownMenuItem>
      </DropdownMenu>
      <Text>{`Presses: ${presses()}`}</Text>
    </View>
  );
}

mount(App);
