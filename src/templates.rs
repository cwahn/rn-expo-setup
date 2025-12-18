use anyhow::Result;
use std::fs;
use std::path::Path;

pub fn create_tsconfig(project_path: &Path) -> Result<()> {
    let tsconfig_path = project_path.join("tsconfig.json");
    let content = r#"{
  "extends": "expo/tsconfig.base",
  "compilerOptions": {
    "strict": true,
    "paths": {
      "@/*": ["./src/*"]
    }
  }
}
"#;
    fs::write(&tsconfig_path, content)?;
    Ok(())
}

pub fn create_app_tsx(project_path: &Path) -> Result<()> {
    let app_file = project_path.join("App.tsx");
    let content = r#"import React from 'react';
import {
  StyleSheet,
  Text,
  View,
  ScrollView,
  StatusBar,
  Platform,
} from 'react-native';
import { SafeAreaProvider, SafeAreaView } from 'react-native-safe-area-context';
import { Card, Button } from './src/components';

export default function App() {
  const [count, setCount] = React.useState(0);

  return (
    <SafeAreaProvider>
      <SafeAreaView style={styles.container}>
        <StatusBar barStyle="dark-content" />
      <ScrollView contentContainerStyle={styles.scrollContent}>
        <View style={styles.header}>
          <Text style={styles.title}>Expo Development Build</Text>
          <Text style={styles.subtitle}>Custom Native Runtime</Text>
        </View>

        <Card title="Platform">
          <Text style={styles.text}>OS: {Platform.OS}</Text>
          <Text style={styles.text}>Version: {Platform.Version}</Text>
        </Card>

        <Card title="Counter Demo">
          <Text style={styles.counterText}>{count}</Text>
          <View style={styles.buttonRow}>
            <Button title="Increment" onPress={() => setCount(count + 1)} />
            <Button title="Reset" onPress={() => setCount(0)} />
          </View>
        </Card>

        <Card title="Features">
          <Text style={styles.text}>✓ Custom Native Modules</Text>
          <Text style={styles.text}>✓ Over-the-Air Updates</Text>
          <Text style={styles.text}>✓ Fast Refresh</Text>
          <Text style={styles.text}>✓ Native Debugging</Text>
        </Card>
        </ScrollView>
      </SafeAreaView>
    </SafeAreaProvider>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: '#f5f5f5',
  },
  scrollContent: {
    padding: 20,
  },
  header: {
    alignItems: 'center',
    marginBottom: 30,
    marginTop: 20,
  },
  title: {
    fontSize: 32,
    fontWeight: 'bold',
    color: '#000',
    marginBottom: 8,
  },
  subtitle: {
    fontSize: 16,
    color: '#666',
  },
  text: {
    fontSize: 16,
    color: '#333',
    marginBottom: 8,
  },
  counterText: {
    fontSize: 48,
    fontWeight: 'bold',
    textAlign: 'center',
    color: '#007AFF',
    marginVertical: 20,
  },
  buttonRow: {
    flexDirection: 'row',
    justifyContent: 'space-around',
    marginTop: 10,
  },
});
"#;

    fs::write(&app_file, content)?;
    Ok(())
}

pub fn create_components(project_path: &Path) -> Result<()> {
    let components_dir = project_path.join("src/components");
    fs::create_dir_all(&components_dir)?;

    // Card component
    let card_content = r#"import React from 'react';
import { View, Text, StyleSheet } from 'react-native';

interface CardProps {
  title: string;
  children: React.ReactNode;
}

export const Card: React.FC<CardProps> = ({ title, children }) => {
  return (
    <View style={styles.card}>
      <Text style={styles.cardTitle}>{title}</Text>
      <View style={styles.cardContent}>{children}</View>
    </View>
  );
};

const styles = StyleSheet.create({
  card: {
    backgroundColor: '#fff',
    borderRadius: 12,
    padding: 20,
    marginBottom: 16,
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.1,
    shadowRadius: 4,
    elevation: 3,
  },
  cardTitle: {
    fontSize: 20,
    fontWeight: 'bold',
    marginBottom: 12,
    color: '#000',
  },
  cardContent: {
    gap: 8,
  },
});
"#;

    fs::write(components_dir.join("Card.tsx"), card_content)?;

    // Button component
    let button_content = r#"import React from 'react';
import {
  TouchableOpacity,
  Text,
  StyleSheet,
  GestureResponderEvent,
} from 'react-native';

interface ButtonProps {
  title: string;
  onPress: (event: GestureResponderEvent) => void;
}

export const Button: React.FC<ButtonProps> = ({ title, onPress }) => {
  return (
    <TouchableOpacity style={styles.button} onPress={onPress}>
      <Text style={styles.buttonText}>{title}</Text>
    </TouchableOpacity>
  );
};

const styles = StyleSheet.create({
  button: {
    backgroundColor: '#007AFF',
    paddingHorizontal: 24,
    paddingVertical: 12,
    borderRadius: 8,
    minWidth: 120,
    alignItems: 'center',
  },
  buttonText: {
    color: '#fff',
    fontSize: 16,
    fontWeight: '600',
  },
});
"#;

    fs::write(components_dir.join("Button.tsx"), button_content)?;

    // Index file
    let index_content = r#"export { Card } from './Card';
export { Button } from './Button';
"#;

    fs::write(components_dir.join("index.ts"), index_content)?;

    Ok(())
}
