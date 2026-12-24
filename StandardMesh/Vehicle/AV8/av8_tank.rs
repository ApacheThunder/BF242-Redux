subshader "av8_tank_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.105882 0.105882 0.105882; 
	materialSpecularPower 50; 
	texture "texture/Vehicle/AV8/AV8";
}
subshader "av8_tank_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.105882 0.105882 0.105882; 
	materialSpecularPower 50;
	twosided true;
	texture "texture/Vehicle/AV8/AV8";
}
